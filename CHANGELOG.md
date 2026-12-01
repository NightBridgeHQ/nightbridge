# Changelog

All notable changes to NightBridge will be documented in this file.

This project follows the spirit of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Security

- Clear 21 RustSEC advisories (quinn-proto, quinn-udp, rustls, rustls-webpki,
  webpki-roots, h2, url, crossbeam-epoch, libsqlite3-sys, curve25519-dalek,
  quick-xml) and the WebUI npm advisories.
- Native resume validates every chunk against the manifest before writing:
  the transfer must be active, the file must be known, and the chunk must lie
  inside the declared size. Verified bytes can no longer be overwritten with
  different content. Only the original peer can resume a transfer, only while
  it is open, and only with the same files; finished transfers cannot be
  replayed. File ids are limited to `[A-Za-z0-9_-]{1,64}` (H-2).
- LocalSend upload tokens are compared in constant time (M-8).
- LocalSend `prepare-upload` is bounded: at most 10,000 files per session,
  32 live sessions, 256-byte file ids and 1 KiB file names; previews and
  metadata are not kept in memory, and a session is freed as soon as all of
  its files arrive instead of waiting for the TTL (M-6).
- Secrets (API token, identity key, LocalSend and native TLS keys) are written
  through one owner-only helper: the temp file is created `0600` instead of
  being chmodded after the write, a stale temp file is never reused, and
  directories created for them are `0700` (M-5).
- The native identity proof now signs the whole `Hello` transcript (protocol
  version, nonce, extensions), and receivers reject other protocol versions,
  so extension or version tampering fails the handshake (M-1).

- The desktop app now ships a Content-Security-Policy: bundle-only scripts,
  styles and fonts, no plugins, frames or form posts; `connect-src` stays open
  to http/https so remote mode can reach any daemon address (M-4).

- The WebUI and desktop app follow the brand palette (`docs/brand/palette.md`):
  same tokens as the site with light and dark themes, bundled IBM Plex Sans and
  Mono (served from `/assets`, no third-party requests), the gothic-bridge mark
  and favicon, a connection status pill, monospace identifiers, readable file
  sizes and dates in the inbox, and blood-red reserved for real errors.

### Fixed

- Operator docs gave the wrong `api.token` path for the systemd service (it is
  `/var/lib/night-bridge/config/night-bridge/api.token`) and a stale native
  port; they now list the real defaults (`53400/udp` native, `53500` gRPC,
  `53501` HTTP + dashboard). The systemd unit and RPM metadata point at the
  real repository.
- The desktop app can talk to a daemon: the HTTP API now answers CORS
  preflights, and tags responses, for the Tauri origins only
  (`tauri://localhost`, `http(s)://tauri.localhost`). Other origins still get
  no CORS headers, and every endpoint still requires the bearer token.
- The WebUI (served by the daemon and bundled in the desktop app) rendered a
  blank page: it was still mounted with the Svelte 4 `new App()` API.

### Changed

- Releases sign `SHA256SUMS` with Sigstore keyless (`SHA256SUMS.cosign.bundle`),
  bound to `release.yml` on a tag. `install.sh` verifies the signature when
  `cosign` is installed; `--require-signature` /
  `NIGHTBRIDGE_REQUIRE_SIGNATURE=1` makes it mandatory.
- Issue templates for bugs and feature requests; security reports go through
  GitHub private vulnerability reporting (SECURITY.md updated).
- **Breaking: project identifiers renamed from `lsi` to `nightbridge`.**
  Crates are now `nightbridge-*`. On the wire and in public surfaces:
  gRPC packages `lsi.*.v1` → `nightbridge.*.v1` (regenerate SDK clients;
  the Python SDK in `sdks/python` is regenerated), QUIC ALPN
  `lsi-native-v1` → `nightbridge-native-v1`, mDNS service
  `_lsi-native._udp` → `_nightbridge._udp`, SAS label `lsi-sas-v1` →
  `nightbridge-sas-v1`, Prometheus metrics `lsi_*` → `nightbridge_*`, and the
  container user `lsi` → `nightbridge`. Binary names and the HTTP API are
  unchanged.
- **Breaking for Native Mesh:** the identity proof format is now v2. Upgrade
  both ends together; an `alpha.1` sender is rejected by a newer receiver.

## [26.5.0-alpha.1] - 2026-05-29

Security hardening from the 2026-05-28 audit, plus the gothic-bridge rebrand
and release automation. Validated by a 9-hour native + LocalSend mesh soak
(2,109 cycles across 17 receiver restarts, flat memory, no leaks).

### Security

- Authenticate the peer identity on the native receive handshake with a
  proof-of-possession signed over the QUIC TLS exporter (channel binding),
  verified before the peer is trusted (C-1).
- Pin the LocalSend peer certificate fingerprint and validate send targets to
  block SSRF (H-3, H-4).
- Bound native chunk-frame size, native transfer size, and LocalSend upload
  size to guard against disk and memory exhaustion (H-1, M-7, C-4).
- Add a `cargo-audit` CI gate and Dependabot, and pin all GitHub Actions to
  commit SHAs (M-2, M-3).

### Added

- Release workflow now builds, checksums, and publishes all artifacts
  automatically on a tag push (Linux and macOS tarballs, `.deb`, SBOM,
  `install.sh`, and `SHA256SUMS`) and pushes the Docker image to
  `ghcr.io/nightbridgehq/nightbridge:<tag>`.
- macOS Intel (`macos-amd64`) release tarball alongside `macos-arm64`.

### Changed

- Persist the native TLS identity across daemon restarts so a receiver restart
  no longer rotates its cert and breaks pinned native mesh sends (OP-1).
- Add the `NBRG_NATIVE_DISABLE_GSO` opt-out for NICs with flaky UDP GSO (OP-2).
- Rebrand to the gothic-bridge identity: favicon, Open Graph assets, site
  header, `docs/brand/palette.md`, and the TUI theme.
- `install.sh` is now POSIX `sh` so `curl | sh` works under dash/ash, and it
  adds the install directory to the shell PATH when needed.

### Fixed

- Site no longer overflows horizontally on mobile from wide code blocks.

## [26.5.0-alpha] - 2026-05-28

### Added

- Rust workspace for the headless NightBridge stack, including core,
  daemon, CLI, protocol, TUI, WebUI, GUI, and rendezvous crates.
- Headless daemon for server, NAS, Raspberry Pi, and homelab deployment.
- CLI for daemon status, inbox operations, LocalSend-compatible sends, native
  sends, WAN lookup, and send-by-peer flows.
- LocalSend v2 compatibility path for receiving from and sending to official
  LocalSend peers on LAN.
- Native QUIC + TLS 1.3 transfer protocol with Ed25519 identity material,
  resumable transfer foundations, and focused native protocol tests.
- HTTP/gRPC daemon API protected by bearer tokens.
- WebUI and TUI surfaces for daemon status and operations.
- WebUI token bootstrap policy that keeps API requests authenticated instead
  of exposing an unauthenticated token endpoint.
- Hook system with stable event schema, HMAC-signed webhooks, exec hooks, and
  daemon dispatcher integration.
- Prometheus metrics plus `/metrics`, `/healthz`, and `/readyz` endpoints.
- Configurable daemon logging formats: `json`, `pretty`, and `compact`.
- systemd unit, Docker skeleton, DEB/RPM packaging metadata, release workflow
  skeleton, checksum script, and SBOM script.
- Python SDK generation/bootstrap scripts and example usage.
- Self-hosted WAN rendezvous service for native peer registration, lookup, and
  notification.
- WAN candidate discovery, dedupe, priority ordering, and direct candidate-pair
  dialing for native QUIC transfers.
- WAN diagnostics for no relay, failed candidate attempts, and likely symmetric
  NAT or firewall failures.
- Linux network namespace WAN smoke harness gated behind explicit opt-in.
- Tauri 2 desktop GUI that bundles the Svelte WebUI.
- Desktop remote daemon mode and standalone local daemon mode.
- GUI surfacing of daemon WAN direct-path failure diagnostics.
- Local Tauri smoke harness and GUI smoke documentation.
- Operator, user, deployment, security, interop, release artifact, and docs-site
  documentation.
- mdBook wrapper for browsing the repository documentation as a small docs site.
- Security threat model, native trust audit, audit invite packet, and security
  disclosure policy.
- Repeatable native soak harness and LocalSend interop matrix documentation.

### Changed

- Native production send paths now require trusted peer certificate identity
  instead of accepting arbitrary server certificates.
- Daemon native transfer paths reject unknown or blocked trusted peers before
  dialing.
- Direct native URL sends require explicit certificate fingerprint material
  when trust metadata is not available.
- LocalSend v2 self-signed TLS compatibility remains isolated to the LocalSend
  compatibility path and is not reused by native protocol sends.
- Desktop WebUI API calls support a configurable daemon API base for remote
  daemon mode.
- WebUI bundle paths are compatible with Tauri packaging.
- Tauri dependency selections are pinned to stay compatible with the Rust 1.78
  project baseline.
- Release artifact documentation distinguishes required binaries from optional
  unsigned desktop bundles and package formats.

### Security

- Native QUIC clients verify the server certificate fingerprint against the
  expected trusted peer before transfer traffic is allowed.
- WAN candidate dialing uses the same native certificate verification boundary
  as direct native sends.
- Rendezvous remains a control-plane service only; it does not relay file bytes
  or authorize transfer data.
- Trust policy enforcement rejects unknown and blocked native peers by default.
- Daemon API access remains bearer-token protected.
- WebUI token bootstrap avoids adding an unauthenticated token recovery
  endpoint.
- Threat model documents trusted assets, attacker assumptions, security
  boundaries, and known limitations for 26.5.
- Security policy and audit invite packet are ready for external review, but no
  third-party audit has been completed yet.

### Fixed

- LocalSend LAN discovery builds in final preflight by enabling the `socket2`
  feature required for multicast `SO_REUSEPORT` setup on Unix hosts.
- Docker release builds use the pinned Rust 1.93.1 toolchain instead of a
  floating `stable` compiler.

### Known Limitations

- `26.5.0-alpha` is published as a GitHub pre-release with validated Linux and
  macOS server tarballs, direct Debian package asset, SBOM, checksums, and
  installer smoke evidence.
- Desktop packages are unsigned pre-release artifacts until platform signing,
  notarization, and updater infrastructure are configured.
- Windows and Linux desktop packages need platform-native validation.
- The GUI WebDriver smoke path requires `tauri-driver` and an interactive-capable
  host to exercise the real app window.
- WAN transfers have no relay fallback; symmetric NAT, carrier-grade NAT, strict
  firewalls, and UDP-blocking networks can prevent direct transfer.
- Rendezvous state is in-memory and disappears on server restart.
- No default public rendezvous service is configured; operators must self-host.
- Existing trusted peers without native certificate metadata must be refreshed
  or re-paired before native WAN auto-send is allowed.
- RPM, APT/PPA, Homebrew, production desktop signing/notarization, and strict
  GUI WebDriver coverage remain deferred.
