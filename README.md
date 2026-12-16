# f4lk-wm

**A modular Rust tiling window manager and cross-platform window-management core.**

Inspired by *Serial Experiments Lain*: dark interfaces, terminal aesthetics,
network culture, and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

## Project status

Early development. The portable layout engine and platform-neutral window
state manager are implemented. The Linux native compositor/window-manager
adapters are not yet production-ready.

Implemented in the shared Rust core:
- Master + Stack, Monocle, and Columns layouts
- Window registration, removal, focus tracking, and workspace movement
- Per-workspace layout and gap settings
- Floating-window exclusion from tiling calculations
- Platform-neutral geometry and placement
- Unit tests and cross-platform CI for Linux, Windows, and macOS
- Unsafe Rust forbidden in the core

Not yet implemented:
- Complete Wayland compositor (Smithay backend is a foundation, not a usable session)
- X11 window-manager adapter
- Native Windows and macOS window-management adapters
- Android system-level window manager (not available to an ordinary app)
- Configuration file, keybinding daemon, panel, and graphical settings UI

## Platform compatibility

The shared core contains no OS-specific windowing dependency. Native adapters
implement the `PlatformBackend` contract and translate native events and
geometry operations to the shared types.

| Platform | Current capability |
|---|---|
| Linux x86-64 / ARM64 | Shared core builds; native Wayland/X11 adapter in development |
| Windows x86-64 | Shared core and tests; native adapter planned |
| macOS ARM64 / x86-64 | Shared core and tests; native adapter planned |
| Android / Termux ARM64 | Rust core development and testing; no system-WM privileges |

Cross-platform core compatibility does not mean one binary can replace every
operating system's native window manager. Wayland, X11, Win32, and macOS each
require their own adapter and platform permissions.

## Build and test the core

Requirements: stable Rust and Cargo.

```sh
git clone https://github.com/j4s3ph4/f4lk-wm
cd f4lk-wm
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run -- --version
```

The current default executable demonstrates the layout engine; it does not
start a desktop session or replace XFCE, sway, or another window manager.

## Core API

The `WindowManager` type tracks native window IDs, workspaces, focus, layouts,
and floating state without depending on a platform API. A backend can call
`arrange_workspace` to obtain geometry and apply it to its native windows.

`PlatformBackend` defines the small adapter boundary for applying placements
and requesting focus. Platform-specific crates should depend on this core
instead of adding OS APIs to the layout/state modules.

## Security

The core forbids unsafe Rust and denies ignored `must_use` results. A future
compositor must run unprivileged, validate client-controlled inputs, and keep
client content and credentials out of logs. See [SECURITY.md](SECURITY.md).

## License

GNU General Public License v3.0 only. See [LICENSE](LICENSE).
