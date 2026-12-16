# f4lk-wm

**Experimental Rust window-management project moving toward a lightweight Niri-based Linux compositor.**

f4lk-wm combines a portable Rust layout/workspace core, a Grayman graphite interface, and privacy-conscious defaults inspired by *Serial Experiments Lain*.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

> **Status: experimental; not a finished or installable desktop compositor.**
>
> The current branch contains the portable Rust core and an early Smithay backend scaffold. The backend does not yet provide a complete desktop session. The Niri migration is a planned foundation change; upstream Niri has not yet been imported into this repository. Do not replace your working XFCE/Sway session with this project.

## Direction: use Niri as the compositor foundation

Rather than reimplementing Wayland window management, f4lk-wm will use [Niri](https://github.com/niri-wm/niri), a Rust/Smithay Wayland compositor, as its upstream foundation. Niri should own the difficult compositor responsibilities: Wayland protocols, surfaces, outputs, input, rendering, and XWayland integration.

f4lk-wm should focus on the downstream product experience:
- Grayman/Wired visual identity and restrained defaults.
- Lightweight configuration and optional extensions.
- Privacy-preserving defaults and security documentation.
- Void Linux session integration, packaging, and reversible installation.
- Reuse of f4lk-wm layouts only where they integrate cleanly without duplicating Niri's compositor state or layout responsibilities.

This is a deliberate migration, not a claim that Niri has already been forked or integrated. See [Niri foundation and security profile](docs/NIRI-FOUNDATION.md) for licensing, architecture, hardening, and acceptance criteria.

## Lightweight and security goals

- Run as the logged-in unprivileged user; never require root, setuid, or ambient capabilities for normal use.
- No telemetry, analytics, remote control, or network listener by default.
- No hidden persistence, process hiding, or covert monitoring.
- Keep IPC local and permission-restricted; keep debug logging opt-in and privacy-safe.
- Avoid bundled background services and duplicate desktop runtimes.
- Prefer event-driven behavior over polling.
- Measure idle CPU and memory before making lightweight/performance claims.
- Preserve upstream security fixes and document downstream patches.

These are design requirements, not guarantees against a compromised host, kernel, or malicious client.

## Current repository status

Implemented in the existing codebase:
- Portable Rust layout and workspace/window state foundations.
- Master + Stack, Monocle, and Columns layout algorithms.
- Grayman theme tokens and design documentation.
- Security/OPSEC baseline and opt-in diagnostics.
- Experimental Smithay protocol scaffold.

Still incomplete:
- A usable compositor with complete surface mapping, outputs, input, rendering, and session lifecycle.
- XWayland/XWM runtime integration.
- GTK 3/4 runtime verification.
- Void Linux packaging and nested-session validation.
- The actual Niri upstream import/fork and downstream integration.

The existing Smithay backend is retained only as historical/experimental work during migration. The target is one Linux Wayland compositor with XWayland compatibility, not two independent window managers merged together.

## Platform scope

| Environment | Intended scope |
|---|---|
| Linux x86-64 / ARM64 | Niri-based Wayland compositor |
| X11 applications on Linux | XWayland compatibility |
| GTK 3/4 | Native Wayland or XWayland, verified per application |
| Windows / macOS | Portable libraries and tooling only, unless separate native backends are developed |
| Android / Termux | Development and core testing only; cannot replace Android's system window manager |

## Build and test current core

Requirements: Rust stable and Cargo.

```sh
git clone https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

These commands validate the current portable core/demo. They do not build or install a complete Niri-based desktop.

## Licensing

The existing f4lk-wm code is GPL-3.0-only. Any Niri-derived distribution must preserve Niri's applicable license, copyright notices, source availability obligations, and attribution. Review the exact upstream revision and all dependency licenses before publishing a combined fork.

See [LICENSE](LICENSE), [SECURITY.md](SECURITY.md), [OPSEC baseline](docs/OPSEC.md), and [Niri foundation plan](docs/NIRI-FOUNDATION.md).
