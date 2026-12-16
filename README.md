# f4lk-wm

**A hybrid Rust tiling window manager: native Wayland with X11 application compatibility.**

Inspired by *Serial Experiments Lain*: dark interfaces, terminal aesthetics,
network culture, and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

## Project status

Early development. The portable layout and window-state core are implemented.
Smithay is the chosen Wayland compositor foundation. The XWayland feature
boundary is now defined, but the actual compositor lifecycle, X11 window
manager callbacks, and desktop session are not yet complete.

## Architecture

One shared Rust window-management engine serves both native Wayland surfaces
and legacy X11 applications:

- **Wayland clients** connect directly to f4lk-wm.
- **X11 clients** run through XWayland, hosted by the Wayland compositor.
- **Shared policy** handles layouts, workspaces, focus, floating windows,
  window rules, and geometry for both kinds of clients.
- **Smithay** provides compositor protocol and backend primitives.

This is a hybrid Wayland compositor with X11 compatibility, not two separate
window managers merged into one process. Smithay's `backend_x11` is a nested
development backend (runs the compositor inside an existing X11 desktop); it
is not a standalone X11 root-window manager. A true standalone X11 session
would require a separate x11rb-based adapter.

## Implemented in the shared Rust core

- Master + Stack, Monocle, and Columns layouts
- Window registration, removal, focus tracking, and workspace movement
- Per-workspace layout and gap settings
- Explicit Wayland/X11 client protocol identity in one shared window model
- Floating-window exclusion from tiling calculations
- Platform-neutral geometry and placement
- Unit tests and cross-platform CI for Linux, Windows, and macOS
- Unsafe Rust forbidden in the core

## Platform status

| Platform | Status |
|---|---|
| Linux Wayland | Smithay foundation; compositor still under development |
| Linux X11 applications | XWayland feature boundary; runtime integration not yet complete |
| Linux standalone X11 session | Separate x11rb adapter planned, not implemented |
| Windows x86-64 | Shared core builds; native adapter planned |
| macOS ARM64 / x86-64 | Shared core builds; native adapter planned |
| Android / Termux ARM64 | Core development/testing only; no system-WM privileges |

Cross-platform core compatibility does not mean one binary can replace every
operating system's native window manager. Native APIs and permissions differ.

## Build and test the core

```sh
git clone https://github.com/j4s3ph4/f4lk-wm
cd f4lk-wm
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## Linux development features

```sh
cargo check --features wayland-compositor
cargo check --features xwayland
cargo check --features nested-compositor
cargo check --features nested-x11
```

X11 application support at runtime also requires the system XWayland executable
and compositor-side XWayland/XWM lifecycle handling. Enabling a Cargo feature
alone does not launch XWayland or make a production-ready desktop session.

## Core API

The `WindowManager` type tracks native window IDs, workspaces, focus, layouts,
and floating state without depending on a platform API. Backends translate
native events into these operations and apply returned geometry to native
surfaces/windows.

## Security

The core forbids unsafe Rust and denies ignored `must_use` results. The
compositor must run unprivileged, validate client-controlled inputs, and avoid
logging client content or credentials. See [SECURITY.md](SECURITY.md).

## Hybrid architecture notes

See [docs/HYBRID-DESIGN.md](docs/HYBRID-DESIGN.md).

## License

GNU General Public License v3.0 only. See [LICENSE](LICENSE).
