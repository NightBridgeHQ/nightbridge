# RPM package skeleton

The daemon package is built with `cargo-generate-rpm` from the `nightbridge-daemon`
manifest.

Expected output:

```bash
cargo build --release -p nightbridge-daemon
cargo generate-rpm -p nightbridge-daemon
```

The package installs:

- `/usr/bin/night-bridge-daemon`
- `/usr/lib/systemd/system/night-bridge.service`
- `/etc/night-bridge/config.toml`

Use `packaging/build-packages.sh --rpm-only --check-tools` to verify local tool
availability before attempting an RPM package build.
