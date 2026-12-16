# f4lk-wm

**A lightweight, security-focused Rust desktop project built around the Niri Wayland compositor.**

f4lk-wm combines the upstream [Niri](https://github.com/niri-wm/niri) compositor with a restrained Grayman graphite identity, X11 application compatibility through Niri's xwayland-satellite integration, and privacy-conscious defaults inspired by *Serial Experiments Lain* and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

> **Status: Niri migration foundation committed; integration and runtime validation in progress.**
>
> The repository pins upstream Niri v26.04 as a Git submodule at `vendor/niri`. A build script verifies the exact upstream commit; CI builds Niri and validates the Grayman KDL profile. A safe user-level installer preserves existing configuration and creates a rollback backup. A complete f4lk-wm desktop is not yet validated: Void session packaging, hardware/runtime tests, GTK/XWayland application checks, and security review remain outstanding. Do not replace your working desktop session yet.

## Project goals

- **Lightweight:** avoid unnecessary daemons, bundled applications, duplicate runtimes, and background services.
- **Secure by default:** unprivileged operation, private local IPC, minimal exposed interfaces, and privacy-safe diagnostics.
- **Wayland first:** use Niri for compositor protocols, windows, outputs, input, rendering, and session behavior.
- **X11 compatibility:** use Niri's XWayland integration for legacy X11 applications.
- **GTK compatibility:** prioritize native GTK 3/4 Wayland support and test XWayland fallback where required.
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

Niri owns compositor responsibilities. f4lk-wm adds the downstream desktop identity, configuration, packaging, and carefully selected extensions. The existing f4lk-wm layout engine will only be reused where it adds value without duplicating Niri's window-management state or creating conflicting behavior.

## Pinned upstream

| Item | Value |
|---|---|
| Upstream | [niri-wm/niri](https://github.com/niri-wm/niri) |
| Release | v26.04 |
| Commit | `8ed0da44d974c32c6877d2f4630c314da0717ecb` |
| Local path | `vendor/niri` |
| Integration | Git submodule |

Fetch and build the pinned upstream source (Void Linux dependencies are documented in [docs/VOID-LINUX.md](docs/VOID-LINUX.md)):

```sh
git submodule update --init --recursive
git submodule status -- vendor/niri
sh scripts/build-niri.sh
```

The script checks the exact upstream commit before building Niri with Cargo. Follow the [upstream build instructions](https://github.com/niri-wm/niri/blob/v26.04/README.md) for native development libraries and runtime requirements. The CI workflow builds the pinned binary and checks its version.

## Grayman configuration

A minimal Grayman layout fragment for Niri v26.04 is available at [`config/niri/grayman-layout.kdl`](config/niri/grayman-layout.kdl). Install it without overwriting your existing settings by running `sh scripts/install-grayman-config.sh`. The installer uses Niri's supported include mechanism, validates the resulting config when Niri is installed, and backs up your previous config before replacing it. It uses compact gaps, muted graphite focus colors, and no startup daemons.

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
| Void Linux + XFCE | Nested testing, then separate session integration |
| Windows / macOS | Portable Rust libraries only; no native compositor promised |
| Android / Termux | Core development/testing only; does not replace Android's system window manager |

Actual compatibility depends on Niri, system packages, drivers, portals, and application behavior. Each target must be tested before it is called supported.

## Current implementation status

Present:
- Portable Rust layout and workspace/window-state foundations.
- Master + Stack, Monocle, and Columns layout algorithms.
- Grayman theme tokens and design documentation.
- Security/OPSEC baseline and opt-in diagnostics.
- Experimental Smithay backend scaffold.
- Niri v26.04 pinned as a Git submodule.
- Build script that verifies the pin and invokes the upstream Niri Cargo build.
- Safe user-level Grayman profile installer with validation and rollback backup.
- CI validation of the Grayman KDL profile against the pinned Niri binary.
- Niri migration, licensing, and security plan.

Outstanding:
- Complete CI verification of the pinned Niri build on supported runners.
- Runtime validation on real Void Linux hardware and compositor session integration.
- Decide which f4lk-wm core features should be ported rather than duplicating upstream behavior.
- GTK 3/4 and XWayland (xwayland-satellite) runtime testing.
- Void Linux session packaging, login entry, and rollback procedure.
- Downstream security review and repeatable performance benchmarks.

Do not treat the old Smithay scaffold as a usable compositor or install this project over a working desktop.

## Development: portable core

The existing f4lk-wm core can be checked with Rust stable and Cargo:

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
```

These commands validate the portable core/demo only. They do not validate the Niri submodule or a complete desktop session.

## Upstream, licensing, and attribution

- Niri upstream: https://github.com/niri-wm/niri
- f4lk-wm repository: https://github.com/j4s3ph4/f4lk-wm

The existing f4lk-wm code is GPL-3.0-only. Niri v26.04 is GPL-3.0-or-later. Preserve the upstream license and copyright notices and comply with applicable GPL obligations for combined or modified distributions. Do not imply endorsement by Niri's maintainers. Audit the complete dependency license set before packaging binaries.

## Documentation

- [Niri foundation and security profile](docs/NIRI-FOUNDATION.md)
- [Void Linux build and XFCE-safe testing](docs/VOID-LINUX.md)
- [Security policy](SECURITY.md)
- [OPSEC baseline](docs/OPSEC.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [Hybrid architecture notes](docs/HYBRID-DESIGN.md)
- [GTK compatibility plan](docs/GTK-COMPATIBILITY.md)
- [Backend implementation status](backend/README.md)

---

Built in Rust by **f4lkN Studios**.