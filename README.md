# f4lk-wm

**A Rust tiling window-management project building toward a native Wayland compositor with X11 application compatibility.**

f4lk-wm combines a platform-neutral window-management core with a Linux compositor architecture based on [Smithay](https://github.com/Smithay/smithay). Its visual direction takes inspiration from *Serial Experiments Lain*: restrained graphite surfaces, muted steel accents, terminal-like clarity, and a quiet “Wired” atmosphere.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

> **Development status: experimental foundation — not a usable daily-driver desktop yet.**
>
> The portable layout/window-state core and design documentation exist. The Linux compositor backend is incomplete: protocol handling, input, outputs, rendering, XWayland lifecycle, session startup, and a complete desktop shell still need implementation and testing. Do not replace your current desktop session with this project.

## Project goals

- Provide predictable tiling layouts and workspace management through a small Rust core.
- Build a native Wayland compositor on Linux using Smithay.
- Support legacy X11 applications through XWayland, sharing the same window policy as native Wayland clients.
- Keep the core portable so it can be developed and tested on Linux, Windows, macOS, and Android/Termux.
- Establish privacy-conscious defaults and a restrained Grayman visual language.
- Keep platform integration modular instead of pretending that every operating system exposes the same window-manager APIs.

## Architecture

```text
                 Native Wayland clients
                          |
                          v
                 Smithay compositor
                          |
             +------------+------------+
             |                         |
             v                         v
       Wayland surfaces           XWayland server
                                       |
                                  X11 clients

             Both feed the same policy layer
                          |
                          v
             f4lk-wm window-management core
             - workspaces and focus
             - layout and geometry
             - floating state
             - shared window identity
```

- **Wayland:** applications will connect directly to the compositor once the required protocol lifecycle is implemented.
- **X11 compatibility:** legacy X11 applications will run through XWayland inside the Wayland session.
- **Shared policy:** both client types are intended to use the same workspace, focus, layout, and geometry rules.
- **Smithay:** supplies compositor protocol and backend primitives; f4lk-wm supplies its own policy and desktop behavior.

This is a Wayland compositor design with X11 application compatibility. It is not two complete window managers combined into one binary. Smithay's `backend_x11` is a nested development backend, not a standalone X11 root-window manager. A separate standalone X11 session would require an independent adapter (for example, using x11rb).

## Implemented core

The current platform-neutral Rust core includes:

- Master + Stack, Monocle, and Columns layout algorithms.
- Window registration and removal.
- Focus tracking and workspace movement.
- Per-workspace layout and gap settings.
- Floating-window state and tiling exclusion.
- Explicit Wayland/X11 protocol identity in the shared model.
- Platform-neutral rectangles and placement results.
- Grayman semantic palette tokens.
- Unit tests and cross-platform CI checks.
- Rust unsafe code forbidden in the core; Clippy denies `unwrap` and `expect`.

These are core-engine capabilities, not proof that a graphical desktop session is operational.

## GTK application compatibility

GTK is an application toolkit, not a compositor dependency. GTK 3 and GTK 4 compatibility is a target through:

1. GDK's native Wayland backend when f4lk-wm implements the protocols required by GTK; or
2. GDK's X11 backend through a working XWayland/XWM integration.

The current backend does not yet implement the complete protocol surface required to run GTK applications. GTK runtime compatibility is **not yet supported**. No GTK library is embedded in the compositor simply to host GTK clients.

See [GTK compatibility notes](docs/GTK-COMPATIBILITY.md).

## Grayman interface direction

The Grayman theme uses graphite backgrounds, quiet borders, muted steel accents, neutral typography, and restrained warning/error states. The theme tokens are implemented; the compositor renderer, panel, launcher, settings interface, and full desktop shell are not.

See [Grayman theme specification](docs/GRAYMAN-THEME.md).

## Security and privacy

The project follows a defensive baseline:

- Run as the logged-in unprivileged user; never require root or setuid.
- Keep runtime sockets private and do not expose control/debug interfaces over TCP.
- Default to no telemetry and no remote reporting.
- Avoid logging window titles, document paths, clipboard contents, keystrokes, credentials, or client buffers.
- Bound and validate client-controlled input before it reaches core state.
- Keep screen capture, input monitoring, and remote-control features opt-in and visibly indicated.
- Do not implement covert persistence, process hiding, or evasion.

These are engineering requirements and documented design constraints, not a claim that the application provides anonymity or protects against a compromised host, kernel, or malicious client.

See [SECURITY.md](SECURITY.md) and [OPSEC baseline](docs/OPSEC.md).

## Diagnostics

Structured diagnostics are opt-in at build time and run time:

```sh
cargo check --features debug-logging
cargo run --features debug-logging -- --debug
F4LK_LOG=debug cargo run --features debug-logging -- --debug
F4LK_LOG=f4lk_wm=trace cargo run --features debug-logging -- --debug
```

Output is written to stderr. Diagnostic events are designed to avoid client content and secrets. The current executable remains a core/demo entry point; enabling logging does not start a compositor session.

See [debugging guide](docs/DEBUGGING.md).

## Platform support

| Environment | Current position |
|---|---|
| Linux | Primary compositor development target; Smithay foundation, runtime incomplete |
| X11 applications on Linux | Planned through XWayland; runtime lifecycle incomplete |
| Standalone X11 session | Not implemented; would need a separate X11 adapter |
| Windows | Portable core development/build target; native window-manager backend not implemented |
| macOS | Portable core development/build target; native window-manager backend not implemented |
| Android / Termux | Core development and testing only; cannot replace Android's system window manager |

“Cross-platform” refers to the portable core and its development checks. It does not mean the same compositor binary can manage windows on every operating system.

## Build and test the core

Requirements: a supported Rust toolchain and Cargo.

```sh
git clone https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm

cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --features debug-logging
cargo build --release
```

The commands above validate/build the current core and executable. They do **not** install a desktop session or launch a production compositor.

## Optional Linux development features

```sh
cargo check --features wayland-compositor
cargo check --features xwayland
cargo check --features nested-compositor
cargo check --features nested-x11
```

These flags enable dependency/backend feature boundaries. They do not by themselves provide a complete Wayland desktop or launch XWayland. Runtime X11 support also requires the system XWayland executable and compositor-side XWayland/XWM lifecycle handling.

## Development roadmap

- [x] Platform-neutral layout and window-state core.
- [x] Shared Wayland/X11 client identity model.
- [x] Grayman theme tokens and design specification.
- [x] Security/OPSEC baseline and opt-in diagnostic foundation.
- [x] GTK 3/4 compatibility target and test plan documented.
- [ ] Complete Wayland compositor lifecycle and xdg-shell handling.
- [ ] Implement seats, keyboard/pointer/touch input, outputs, and focus transitions.
- [ ] Implement buffer handling and rendering.
- [ ] Integrate XWayland startup, XWM callbacks, and lifecycle management.
- [ ] Add a usable panel, launcher, configuration, and session startup.
- [ ] Validate GTK 3/4 native Wayland and XWayland behavior on real sessions.
- [ ] Add packaging, signed release artifacts, checksums, and installation guidance after runtime validation.

## Project documentation

- [Hybrid architecture](docs/HYBRID-DESIGN.md)
- [GTK compatibility](docs/GTK-COMPATIBILITY.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [Debugging](docs/DEBUGGING.md)
- [OPSEC baseline](docs/OPSEC.md)
- [Security policy](SECURITY.md)

## License

Licensed under the **GNU General Public License v3.0 only**. See [LICENSE](LICENSE).
