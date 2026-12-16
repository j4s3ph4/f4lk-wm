# f4lk-wm

**A lightweight, security-focused Rust desktop built on the Niri Wayland compositor.**

f4lk-wm is a downstream desktop project combining the proven [Niri](https://github.com/niri-wm/niri) compositor foundation with a restrained Grayman interface, practical X11 application compatibility, and privacy-first defaults. Its visual direction takes inspiration from the atmosphere of *Serial Experiments Lain* and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

> **Development status: migration in progress.**
>
> The current f4lk-wm repository has a portable Rust window-management core and an experimental Smithay backend. The Niri source has not yet been imported into this repository. This project is not yet a complete, installable desktop environment. Keep your existing desktop session until the Niri-based build has passed its runtime and security tests.

## Project goals

- **Lightweight:** avoid unnecessary daemons, bundled applications, duplicate runtimes, and background services.
- **Secure by default:** unprivileged operation, private local IPC, minimal exposed interfaces, and privacy-safe diagnostics.
- **Wayland first:** use Niri for compositor protocol handling, windows, outputs, input, rendering, and session behavior.
- **X11 compatibility:** support legacy X11 applications through XWayland rather than maintaining a second compositor.
- **GTK compatibility:** prioritize native GTK 3/4 Wayland support and validate XWayland fallback where required.
- **Distinct identity:** Grayman graphite surfaces, muted steel accents, restrained typography, and clear focus states.
- **Maintainable Rust:** keep downstream patches small, documented, tested, and aligned with upstream security fixes.

## Architecture

```text
                 f4lk-wm desktop
                        |
          +-------------+-------------+
          |                           |
     Grayman UX                 Security profile
     Configuration              Privacy defaults
     Void integration            Local IPC policy
          |                           |
          +-------------+-------------+
                        |
                Niri compositor
                 Rust / Smithay
                        |
          +-------------+-------------+
          |                           |
    Native Wayland              XWayland bridge
    GTK / Qt / apps             X11 applications
```

Niri owns compositor responsibilities. f4lk-wm adds the downstream desktop identity, configuration, packaging, and carefully selected extensions. The existing f4lk-wm layout engine will only be integrated where it adds value without duplicating Niri's window-management state or creating conflicting behavior.

## Security and privacy

The project aims to:
- Run as the logged-in user without root, setuid, or ambient capabilities.
- Ship with no telemetry, analytics, remote-control service, or network listener.
- Keep compositor control interfaces local and permission-restricted.
- Avoid logging keystrokes, clipboard contents, credentials, document paths, or sensitive window metadata.
- Make diagnostics opt-in and privacy-safe.
- Validate configuration and bound resource-consuming inputs.
- Avoid hidden persistence, process hiding, covert monitoring, and security-check bypasses.
- Track upstream Niri fixes and review dependency/security advisories.

These are engineering goals, not a guarantee against vulnerabilities in the host, kernel, compositor, drivers, applications, or dependencies.

## Performance principles

“Lightweight” will be measured, not advertised without evidence. The project will:
- Start with a minimal Niri-based session.
- Prefer system-provided GTK, portals, fonts, and XWayland components.
- Avoid idle polling and unnecessary resident processes.
- Keep optional features disabled until requested.
- Record idle CPU, memory, startup time, and workload measurements against unmodified Niri.

No memory or performance figures are claimed until repeatable benchmarks exist.

## Compatibility targets

| Platform / application | Target |
|---|---|
| Linux x86-64 | Niri-based Wayland desktop |
| Linux ARM64 | Niri-based Wayland desktop, hardware permitting |
| Wayland applications | Native compositor support |
| X11 applications | XWayland compatibility |
| GTK 3 / GTK 4 | Native Wayland; XWayland fallback as needed |
| Void Linux + XFCE | Development, nested testing, and session integration |
| Windows / macOS | Portable Rust libraries only; no native compositor promised |
| Android / Termux | Core development/testing only; does not replace Android's system window manager |

Actual compatibility depends on the imported Niri revision, system packages, drivers, portals, and application behavior. Each target must be tested before it is called supported.

## Current implementation status

Already present in this repository:
- Portable Rust layout and workspace/window-state foundations.
- Master + Stack, Monocle, and Columns layout algorithms.
- Grayman theme tokens and design documentation.
- Security/OPSEC baseline and opt-in diagnostics.
- Experimental Smithay backend scaffold.
- Niri migration architecture and security plan.

Not yet completed:
- Importing and building a pinned Niri upstream revision in the downstream project.
- Applying and testing f4lk-wm branding/configuration on that foundation.
- GTK 3/4 and XWayland runtime test coverage.
- Void Linux packaging, session entry, and rollback procedure.
- Reproducible performance benchmarks and downstream security review.

Do not treat the existing Smithay scaffold as a usable compositor or install this project over a working desktop.

## Development

The existing portable core can be checked with Rust stable and Cargo:

```sh
git clone https://github.com/j4s3ph4/f4lk-wm.git
cd f4lk-wm
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

These commands validate the current core/demo only. They do not build the planned Niri-based desktop.

## Upstream, licensing, and attribution

- Niri upstream: https://github.com/niri-wm/niri
- f4lk-wm repository: https://github.com/j4s3ph4/f4lk-wm

The existing f4lk-wm code is licensed under GPL-3.0-only. Before importing Niri, pin and review the exact upstream revision, preserve all upstream copyright and license notices, comply with applicable source-distribution obligations, and audit the complete dependency license set. Do not imply that upstream Niri authors endorse this downstream project.

## Documentation

- [Niri foundation and security profile](docs/NIRI-FOUNDATION.md)
- [Security policy](SECURITY.md)
- [OPSEC baseline](docs/OPSEC.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [Hybrid architecture notes](docs/HYBRID-DESIGN.md)
- [GTK compatibility plan](docs/GTK-COMPATIBILITY.md)
- [Backend implementation status](backend/README.md)

---

Built in Rust by **f4lkN Studios**.