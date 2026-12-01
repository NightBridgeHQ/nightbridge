# Debian package skeleton

The daemon package is built with `cargo-deb` from the `nightbridge-daemon` manifest.

Expected output:

```bash
cargo build --release -p nightbridge-daemon
cargo deb -p nightbridge-daemon
```

The package installs:

- `/usr/bin/night-bridge-daemon`
- `/lib/systemd/system/night-bridge.service`
- `/etc/night-bridge/config.toml`

Use `packaging/build-packages.sh --deb-only --check-tools` to verify local tool
availability before attempting a Debian package build. Use
`packaging/build-packages.sh --deb-only` for the 26.5 Debian/systemd release
smoke because RPM packaging is deferred for this release.

NightBridge 26.5 requires Rust 1.85 or newer. Use the pinned `cargo-deb`
release for reproducible package metadata:

```bash
cargo install cargo-deb --version 3.6.2 --locked
```

The daemon build also requires `protoc`:

```bash
sudo apt-get install protobuf-compiler
```
