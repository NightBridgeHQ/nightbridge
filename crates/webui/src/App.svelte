<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import {
    appState,
    connectEvents,
    disconnectEvents,
    loadDesktopSettings,
    refreshSnapshot,
    saveDesktopSettings,
    setToken,
    startStandaloneDaemon,
    stopStandaloneDaemon,
    type GuiMode
  } from "./state";

  type Tab = "Dashboard" | "Peers" | "Transfers" | "Inbox" | "Settings";

  const tabs: Tab[] = ["Dashboard", "Peers", "Transfers", "Inbox", "Settings"];
  let activeTab: Tab = "Dashboard";
  let tokenInput = "";
  let endpointInput = "";
  let modeInput: GuiMode = "remote";

  $: state = $appState;
  $: snapshot = state.snapshot;
  $: trustedCount = snapshot?.trustedPeers.length ?? 0;
  $: lanCount = snapshot?.lanPeers.length ?? 0;
  $: inboxCount = snapshot?.inbox.length ?? 0;
  $: transferCount = snapshot?.transfers.length ?? 0;
  $: transferFailure =
    state.lastEvent?.type === "transfer_failed" && state.lastEvent.error?.message
      ? {
          transferId: state.lastEvent.transfer_id,
          code: state.lastEvent.error.code,
          message: state.lastEvent.error.message
        }
      : null;
  $: statusValue = state.connection === "connected" ? "online" : state.connection;
  $: standaloneLabel = state.guiMode === "standalone" ? `standalone ${state.standalone}` : "remote daemon";
  $: tokenInput = state.token;
  $: endpointInput = state.apiBase;
  $: modeInput = state.guiMode;
  $: showDesktopSetup = state.isDesktop && (!state.token || (state.guiMode === "remote" && !state.apiBase));

  onMount(() => {
    void loadDesktopSettings().then(() => refreshSnapshot()).then(connectEvents);
  });

  onDestroy(() => {
    disconnectEvents();
  });

  function saveToken(): void {
    setToken(tokenInput);
    void refreshSnapshot().then(connectEvents);
  }

  function saveDesktopConnection(): void {
    if (modeInput === "standalone") {
      void saveDesktopSettings(modeInput, "", "")
        .then(startStandaloneDaemon)
        .then(refreshSnapshot)
        .then(connectEvents);
      return;
    }

    void saveDesktopSettings(modeInput, endpointInput, tokenInput).then(refreshSnapshot).then(connectEvents);
  }

  function stopStandalone(): void {
    void stopStandaloneDaemon();
  }

  // Same units as the TUI (crates/tui/src/theme.rs human_bytes).
  function humanBytes(bytes: number): string {
    const units = ["B", "KB", "MB", "GB", "TB"];
    if (bytes < 1024) return `${bytes} B`;
    let value = bytes;
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
      value /= 1024;
      unit += 1;
    }
    return `${value.toFixed(1)} ${units[unit]}`;
  }

  function formatDate(unixSeconds: number): string {
    return new Date(unixSeconds * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
  }
</script>

<main class="shell">
  <header class="topbar">
    <div class="brand">
      <svg class="brand-mark" viewBox="0 0 100 100" role="img" aria-label="NightBridge logo">
        <circle class="nb-moon" cx="61" cy="23" r="9"></circle>
        <g class="nb-struct" fill="none" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
          <path d="M16 50 H84"></path>
          <path d="M32 78 Q34 56 50 48 Q66 56 68 78"></path>
          <path d="M23 50 V80 M77 50 V80"></path>
        </g>
        <circle class="nb-node" cx="16" cy="50" r="4"></circle>
        <circle class="nb-node" cx="84" cy="50" r="4"></circle>
        <circle class="nb-accent" cx="50" cy="46.5" r="3.4"></circle>
      </svg>
      <div>
        <h1>NightBridge</h1>
        <p>{snapshot?.status.alias ?? "Daemon dashboard"}</p>
      </div>
    </div>
    <div class="topbar-actions">
      <span class="pill" class:connected={state.connection === "connected"} class:error={state.connection === "error"}>
        {statusValue}
      </span>
      <button type="button" on:click={() => void refreshSnapshot().then(connectEvents)}>Refresh</button>
    </div>
  </header>

  {#if showDesktopSetup}
    <section class="desktop-setup card" aria-label="Desktop connection setup">
      <div class="mode-switch" role="group" aria-label="Desktop mode">
        <button
          type="button"
          class:active={modeInput === "remote"}
          on:click={() => (modeInput = "remote")}
        >
          Remote daemon
        </button>
        <button
          type="button"
          class:active={modeInput === "standalone"}
          on:click={() => (modeInput = "standalone")}
        >
          Standalone local daemon
        </button>
      </div>

      {#if modeInput === "remote"}
        <label for="remote-endpoint">Daemon endpoint</label>
        <input id="remote-endpoint" type="url" placeholder="http://127.0.0.1:53317" bind:value={endpointInput} />
      {/if}

      {#if modeInput === "remote"}
        <label for="desktop-api-token">API token</label>
        <input id="desktop-api-token" type="password" bind:value={tokenInput} autocomplete="off" />
      {:else}
        <p class="event">Standalone daemon: {state.standalone}</p>
      {/if}

      <div class="actions">
        <button type="button" class="primary" on:click={saveDesktopConnection}>
          {modeInput === "standalone" ? "Start" : "Connect"}
        </button>
        {#if state.guiMode === "standalone" && state.standalone === "running"}
          <button type="button" on:click={stopStandalone}>Stop</button>
        {/if}
      </div>
      {#if state.error}<p class="error">{state.error}</p>{/if}
    </section>
  {/if}

  <section class="summary" aria-label="Daemon summary">
    <article class="card">
      <span>Daemon</span>
      <strong>{statusValue}</strong>
      <small>{snapshot?.status.version ?? state.error ?? standaloneLabel}</small>
    </article>
    <article class="card">
      <span>Peers</span>
      <strong>{trustedCount + lanCount}</strong>
      <small>{trustedCount} trusted, {lanCount} LAN</small>
    </article>
    <article class="card">
      <span>Transfers</span>
      <strong>{transferCount}</strong>
      <small>Active sessions</small>
    </article>
    <article class="card">
      <span>Inbox</span>
      <strong>{inboxCount}</strong>
      <small>Received files</small>
    </article>
  </section>

  <section class="workspace">
    <nav aria-label="Dashboard sections">
      {#each tabs as tab}
        <button
          type="button"
          class:active={activeTab === tab}
          aria-current={activeTab === tab ? "page" : undefined}
          on:click={() => (activeTab = tab)}
        >
          {tab}
        </button>
      {/each}
    </nav>

    <div class="panel card">
      {#if activeTab === "Dashboard"}
        <h2>Dashboard</h2>
        <dl class="facts">
          <div><dt>Fingerprint</dt><dd class:mono={snapshot} class:placeholder={!snapshot}>{snapshot?.status.fingerprint ?? "Not connected"}</dd></div>
          <div><dt>Inbox</dt><dd class:mono={snapshot} class:placeholder={!snapshot}>{snapshot?.status.inbox_dir ?? "Not loaded"}</dd></div>
          <div><dt>LocalSend port</dt><dd class:mono={snapshot} class:placeholder={!snapshot}>{snapshot?.status.localsend_port ?? "–"}</dd></div>
          <div><dt>Native port</dt><dd class:mono={snapshot} class:placeholder={!snapshot}>{snapshot?.status.native_port ?? "–"}</dd></div>
        </dl>
        {#if state.lastEvent}
          <p class="event">Last event: {state.lastEvent.type ?? "daemon"}</p>
        {/if}
        {#if transferFailure}
          <div class="diagnostic" role="status">
            <strong>{transferFailure.code ?? "transfer failed"}</strong>
            <span>{transferFailure.message}</span>
            {#if transferFailure.transferId}<small>{transferFailure.transferId}</small>{/if}
          </div>
        {/if}
      {:else if activeTab === "Peers"}
        <h2>Peers</h2>
        <div class="table">
          {#each snapshot?.trustedPeers ?? [] as peer}
            <div class="row">
              <span class:mono={!peer.label}>{peer.label || peer.fingerprint}</span>
              <small>{peer.policy}</small>
            </div>
          {/each}
          {#each snapshot?.lanPeers ?? [] as peer}
            <div class="row">
              <span>{peer.alias}</span>
              <small class="mono">{peer.address}:{peer.port}</small>
            </div>
          {/each}
          {#if trustedCount + lanCount === 0}<p class="empty">No peers loaded</p>{/if}
        </div>
      {:else if activeTab === "Transfers"}
        <h2>Transfers</h2>
        {#if transferFailure}
          <div class="diagnostic" role="status">
            <strong>{transferFailure.code ?? "transfer failed"}</strong>
            <span>{transferFailure.message}</span>
            {#if transferFailure.transferId}<small>{transferFailure.transferId}</small>{/if}
          </div>
        {/if}
        {#if transferCount === 0}
          <p class="empty">No active transfers</p>
        {:else}
          <pre>{JSON.stringify(snapshot?.transfers, null, 2)}</pre>
        {/if}
      {:else if activeTab === "Inbox"}
        <h2>Inbox</h2>
        <div class="table">
          {#each snapshot?.inbox ?? [] as entry}
            <div class="row file">
              <span>{entry.file_name}</span>
              <small class="modified">{formatDate(entry.modified_unix_seconds)}</small>
              <small title={`${entry.size} bytes`}>{humanBytes(entry.size)}</small>
            </div>
          {/each}
          {#if inboxCount === 0}<p class="empty">Inbox is empty</p>{/if}
        </div>
      {:else}
        <h2>Settings</h2>
        <form class="settings" on:submit|preventDefault={saveToken}>
          {#if state.isDesktop}
            <label for="settings-mode">Desktop mode</label>
            <select id="settings-mode" bind:value={modeInput}>
              <option value="remote">Remote daemon</option>
              <option value="standalone">Standalone local daemon</option>
            </select>
            {#if modeInput === "remote"}
              <label for="settings-endpoint">Daemon endpoint</label>
              <input id="settings-endpoint" type="url" bind:value={endpointInput} autocomplete="off" />
            {:else}
              <p class="event">Standalone daemon: {state.standalone}</p>
            {/if}
          {/if}
          {#if !state.isDesktop || modeInput === "remote"}
            <label for="api-token">API token</label>
            <input id="api-token" type="password" bind:value={tokenInput} autocomplete="off" />
          {/if}
          {#if state.isDesktop}
            <button type="button" class="primary" on:click={saveDesktopConnection}>Save connection</button>
            {#if state.guiMode === "standalone" && state.standalone === "running"}
              <button type="button" on:click={stopStandalone}>Stop standalone daemon</button>
            {/if}
          {:else}
            <button type="submit" class="primary">Save token</button>
          {/if}
        </form>
        {#if state.error}<p class="error">{state.error}</p>{/if}
      {/if}
    </div>
  </section>
</main>
