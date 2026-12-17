# max-monitor

<img src="packaging/max-monitor.svg" alt="max-monitor" width="96" align="right">

A native Linux task manager and system monitor with a `Rust` core and a `Qt 6 / QML` UI, built to feel at home on both **GNOME** and **KDE Plasma** (dark/light mode and accent color from `xdg-desktop-portal`).

The app is fully local: it makes no network requests, has no `CDN` dependencies, and never runs with `root` privileges.

## Features

The full, up-to-date list lives in [FEATURES.md](FEATURES.md). Summary:

- **Tabbed live dashboard:** `CPU` (total, per-core, frequency, `RAPL`, `Load Average`, power profile), memory (`RAM`/`Swap`/`ZRAM`/`PSI`), `GPU` (`NVIDIA`/`AMD`/`Intel`), storage and `S.M.A.R.T`, network, battery and sensors. Each section is polled only while it is open.
- **Process management:** flat and tree views, desktop applications grouped with real names and icons from `.desktop` files plus quit-app for the whole group, conditional filters (`ram:>500MB`, `cpu:>10`, `state:zombie`), `htop`/`btop`-style keys (`F5`, `F6`, `F9`, `/`), signals, freeze/resume, `Nice`, `CPU Affinity`, and `cgroups v2` limits.
- **Process inspector and open ports:** full command line, `PSS`, `Disk I/O`, open files, ports and sockets per process; a dedicated `Open Ports` tab mapping each port to its owning process.
- **Services and logs:** `systemd` management (user and system) with live `journalctl`, `System`/`Kernel`/`Boot`/`User`/`Auth` logs with severity filter, `XDG Autostart` management and boot analysis (`systemd-analyze`).
- **Power tools:** `Spike Catcher` for past usage peaks, `Docker`/`Podman` container management, desktop alerts on threshold crossings, command palette (`Ctrl+K`), floating `Compact HUD`, live metric number on the `Tray` icon, `About This PC` page, and diagnostic reports (`Markdown` / `JSON`).

## Architecture

| Part | Technology | Role |
|------|------------|------|
| `core/` | Rust (edition 2021) | `max-monitor-core` library with a `C ABI` and the `max-monitor-cli` binary — the only place that reads `/proc`, `/sys`, sensors and `GPU` data and computes rates |
| `ui/` | C++20 + Qt 6 (`Quick`, `QuickControls2`, `Widgets`, `DBus`, `Svg`) + QML | Main window, core bridge (`MonitorBridge`) and adaptive theme (`ThemeBridge`) |
| `packaging/` | — | `.desktop` file and `SVG` icon for desktop integration |

The Rust core is linked into the `CMake` build as a static library (`core/target/release/libmax_monitor_core.a`).

## Prerequisites

- `rustc` and `cargo`
- `cmake` (≥ 3.22), `ninja`, a compiler with `C++20` support
- `Qt 6`: on Debian/Ubuntu `qt6-base-dev`, `qt6-declarative-dev`, `qt6-svg-dev`, `qt6-tools-dev` and `libqt6dbus6`
- Optional runtime tools (if missing, the app keeps working and shows a status message instead of crashing): `systemctl`, `journalctl`, `systemd-analyze`, `smartctl`, `nvidia-smi`, `docker` / `podman`

## Build and run

```bash
# Full build: Rust core (release) + Qt 6 UI
make build

# Run Rust and C++/Qt tests
make test

# Run the app
make run

# Text diagnostic report from the CLI
make cli
# or directly:
cargo run --manifest-path core/Cargo.toml --bin max-monitor-cli -- snapshot
cargo run --manifest-path core/Cargo.toml --bin max-monitor-cli -- json
```

`make check` validates the docs with the local `check-agents.sh` script.

### Desktop install

```bash
./install.sh              # launcher in ~/.local/bin/max-monitor, .desktop file, icon, KDE cache refresh
./install.sh --uninstall  # remove all three
```

The launcher points at the binary inside this checkout (`build/max-monitor`), so no reinstalling is needed after `make build`. Manual install works the same way (the `.desktop` file's `Exec=` and `Icon=` both use `max-monitor`):

```bash
install -Dm755 build/max-monitor ~/.local/bin/max-monitor
install -Dm644 packaging/max-monitor.desktop ~/.local/share/applications/max-monitor.desktop
install -Dm644 packaging/max-monitor.svg ~/.local/share/icons/hicolor/scalable/apps/max-monitor.svg
update-desktop-database ~/.local/share/applications && kbuildsycoca6 --noincremental
```

## Privileges and security

- The app always runs as a regular user. Operations that need administrator rights (e.g. controlling system services) go through `Polkit` / `pkexec` only when needed.
- External tools are invoked with explicit argument arrays, never `sh -c`; `PID`s, `systemd` unit names and container names are validated before use.
- The full regression rules are in [security_guides.md](security_guides.md).

## Repository layout

```text
core/       Rust core: metrics, process, ports, gpu, history, logs, systemd, apps, containers, about, snapshot, ffi
ui/         Qt 6 / QML app: src/ (C++ and bridges), qml/pages and qml/components, tests/
packaging/  .desktop file and icon
live docs:  FEATURES.md (features), features-log.md (phase history), security_guides.md (security), AGENTS.md (dev guide)
```

## Docs

- [FEATURES.md](FEATURES.md) — single source of truth for product features
- [features-log.md](features-log.md) — development phase history
- [security_guides.md](security_guides.md) — security rules
- [AGENTS.md](AGENTS.md) — developer/agent guide
