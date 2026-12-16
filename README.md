# f4lk-wm

**Experimental Rust tiling window-management core and Linux Wayland compositor scaffold, with planned XWayland application compatibility.**

f4lk-wm is a Rust project with a portable layout/window-state engine and a separate Linux backend based on [Smithay](https://github.com/Smithay). The design combines a restrained Grayman graphite interface, explicit privacy boundaries, and a hybrid Wayland/X11 application strategy.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

> **Status: experimental foundation, not a finished window manager.**
>
> The shared Rust core is implemented and tested. The Smithay backend now publishes an automatically selected Wayland socket, registers `wl_compositor` and `xdg_wm_base`, accepts clients, and dispatches/flushes protocol requests. It sends initial configure events for toplevels and popups, but does not yet map, position, focus, or render windows. Outputs, input, XWayland, and a desktop session remain unimplemented. Do not use it as a replacement for XFCE, Sway, or another working desktop.

## Vision

- A predictable tiling engine with Master + Stack, Monocle, and Columns layouts.
- A native Wayland compositor for Linux, built incrementally on Smithay.
- X11 application compatibility through XWayland, sharing the same window/workspace policy.
- A portable core that can be developed and tested across Linux, Windows, macOS, and Android/Termux.
- Privacy-conscious defaults, opt-in diagnostics, and no default telemetry.
- A minimal Grayman interface inspired by the atmosphere of *Serial Experiments Lain*.

## Architecture

```text
 Wayland applications ───────┐
                             v
                       Smithay backend
                             ^
 X11 applications -> XWayland
                             |
                             v
                 Shared f4lk-wm core
                 - workspaces / focus
                 - layout / geometry
                 - floating state
                 - client protocol identity
```

The intended Linux architecture is one Wayland compositor with XWayland compatibility. It is not two independent window managers merged together. Smithay's `backend_x11` is a nested development backend, not a standalone X11 root-window manager. A standalone X11 session would need a separate adapter (for example, based on x11rb).

## What works today

### Portable core

- Master + Stack, Monocle, and Columns layout algorithms.
- Window registration/removal and focus tracking.
- Workspace creation, removal, and window movement.
- Per-workspace layout and gap settings.
- Floating-window state and exclusion from tiling calculations.
- Shared client model with Wayland/X11 protocol identity.
- Platform-neutral geometry and placement results.
- Grayman semantic color tokens.
- Unit tests and cross-platform build checks.
- Unsafe Rust forbidden in the root core; Clippy denies `unwrap` and `expect`.

### Linux backend

The independent `backend/` crate is an **early Wayland protocol foundation**, not a usable desktop compositor. It publishes a Wayland socket, registers `wl_compositor` and `xdg_wm_base`, accepts clients, and sends initial configure events for toplevel and popup surfaces. Window mapping/positioning, seats/input, outputs, buffer rendering, surface-to-core mapping, and session lifecycle remain unimplemented.

Backend-specific status and ordered implementation gates: [backend/README.md](backend/README.md).

## GTK and X11 application compatibility

GTK is an application toolkit; it does not need to be linked into the compositor. The target is:

- GTK 3/4 native Wayland through GDK once the required Wayland protocols are implemented.
- GTK 3/4 X11 through XWayland once its process and XWM lifecycle are implemented.

Neither path is runtime-supported yet. Enabling a Cargo feature only enables dependency/backend code; it does not create a usable desktop. See [GTK compatibility](docs/GTK-COMPATIBILITY.md).

## Grayman interface

A low-noise graphite palette, muted steel accents, neutral typography, thin borders, and restrained state colors. Theme tokens and design guidance exist; renderer, panel, launcher, settings UI, and complete desktop shell remain future work.

See [Grayman theme specification](docs/GRAYMAN-THEME.md).

## Security and privacy baseline

- Run as the logged-in unprivileged user; never root or setuid.
- Validate runtime directory ownership and keep Wayland sockets private.
- No default telemetry, remote reporting, or TCP control/debug listener.
- Treat client metadata and protocol payloads as untrusted and bounded.
- Do not log window titles, document paths, clipboard contents, keystrokes, credentials, or client buffers.
- Keep screen capture, input monitoring, and remote control opt-in and visibly indicated.
- No covert persistence, process hiding, or evasion.

These are documented engineering requirements, not guarantees of anonymity or protection from a compromised host, kernel, or malicious client.

See [SECURITY.md](SECURITY.md) and [OPSEC baseline](docs/OPSEC.md).

## Diagnostics

Opt-in structured diagnostics:

```sh
cargo check --features debug-logging
cargo run --features debug-logging -- --debug
F4LK_LOG=debug cargo run --features debug-logging -- --debug
F4LK_LOG=f4lk_wm=trace cargo run --features debug-logging -- --debug
```

Logs go to stderr and are designed to omit client content and secrets. The root executable remains a portable layout-engine demonstration; debug mode does not launch the compositor. The separate Smithay backend is an experimental protocol scaffold, not a usable desktop. See [debugging guide](docs/DEBUGGING.md).

## Platform status

| Environment | Status |
|---|---|
| Linux Wayland | Primary compositor target; backend scaffold only |
| Linux X11 applications | Planned through XWayland; not runtime-ready |
| Standalone X11 session | Not implemented; separate adapter required |
| Windows | Portable core build/test target; no native WM backend |
| macOS | Portable core build/test target; no native WM backend |
| Android / Termux | Core development/testing only; cannot replace Android's system WM |

“Cross-platform” describes the shared core and development checks, not a single native compositor that manages every operating system.

## Build and test

Requirements: Rust stable toolchain and Cargo.

```sh
git clone https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm

cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --features debug-logging
cargo build --release
```

These commands build and test the portable core/demo. They do not install or start a desktop session.

## Linux backend checks

From the repository root:

```sh
cargo check --manifest-path backend/Cargo.toml
cargo check --manifest-path backend/Cargo.toml --features xwayland
cargo check --manifest-path backend/Cargo.toml --features nested-winit
cargo check --manifest-path backend/Cargo.toml --features nested-x11
cargo fmt --manifest-path backend/Cargo.toml -- --check
cargo test --manifest-path backend/Cargo.toml
cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings
```

The root crate also exposes optional Smithay development features:

```sh
cargo check --features wayland-compositor
cargo check --features xwayland
cargo check --features nested-compositor
cargo check --features nested-x11
```

Feature checks are compile-time checks only. X11 runtime compatibility additionally requires an installed XWayland executable and a complete compositor-side XWM lifecycle.

## Roadmap

- [x] Portable layout and window/workspace state engine.
- [x] Shared Wayland/X11 client identity model.
- [x] Grayman theme tokens and design specification.
- [x] Security/OPSEC baseline and opt-in diagnostic foundation.
- [x] Smithay backend crate, private Wayland socket setup, `wl_compositor`, and initial xdg-shell configure handling.
- [x] GTK 3/4 compatibility target and test plan.
- [x] Validate runtime directory ownership/permissions and apply a private socket umask.\n- [ ] Complete xdg-shell configure/ack, popup placement, and surface lifecycle.
- [ ] Seat/input handling and focus transitions.
- [ ] Output discovery, rendering, buffer import, and presentation.
- [ ] Map native Wayland surfaces to shared core windows.
- [ ] XWayland process startup and XWM lifecycle.
- [ ] Nested runtime integration tests with GTK 3/4 clients.
- [ ] Production DRM/udev session, desktop shell, packaging, signed artifacts, and release validation.

## Documentation

- [Backend implementation status](backend/README.md)
- [Hybrid architecture](docs/HYBRID-DESIGN.md)
- [GTK compatibility](docs/GTK-COMPATIBILITY.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [Debugging](docs/DEBUGGING.md)
- [OPSEC baseline](docs/OPSEC.md)
- [Security policy](SECURITY.md)

## License

GNU General Public License v3.0 only. See [LICENSE](LICENSE).
