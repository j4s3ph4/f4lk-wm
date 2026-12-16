# f4lk-wm

**A lightweight Rust desktop project built around the Niri Wayland compositor.**

f4lk-wm combines the upstream [Niri](https://github.com/niri-wm/niri) compositor with a restrained Grayman graphite identity, privacy-conscious defaults, and a modular Rust core. Its visual direction draws inspiration from *Serial Experiments Lain*, terminal culture, and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0-only](https://img.shields.io/badge/License-GPL--3.0--only-blue.svg)](LICENSE)

> **Status: early development.** The portable Rust layout core is implemented. Niri v26.04 is pinned as a Git submodule, and the repository includes a Grayman configuration fragment, a user-level installer, and CI build/validation jobs. A complete f4lk-wm desktop session has not yet been validated on real hardware. Do not replace your existing desktop session.

## Project goals

- **Wayland first:** build on Niri for compositor, window, output, input, and rendering responsibilities.
- **Lightweight:** avoid unnecessary background services, bundled applications, and duplicate compositor functionality.
- **Security-conscious:** run unprivileged, minimize exposed interfaces, keep diagnostics opt-in, and avoid telemetry by default.
- **Legacy application support:** use Niri's XWayland integration for X11 applications.
- **GTK compatibility:** prioritize native GTK 3/4 Wayland operation and test XWayland fallback where necessary.
- **Distinct interface:** use Grayman graphite surfaces, muted steel accents, restrained typography, and clear focus states.
- **Portable Rust core:** keep reusable layout and geometry logic independent of platform-specific windowing libraries.

## Current implementation

Implemented in the repository:

- Portable Rust layout and geometry core.
- Master + Stack, Monocle, and Columns layout algorithms.
- Automated core tests.
- Grayman theme and Niri configuration fragment.
- Niri v26.04 pinned as a Git submodule.
- Build script that checks the pinned upstream revision.
- User-level Grayman configuration installer with validation and backup/rollback support.
- Rust and Niri-related CI build/validation jobs.
- Security policy and documented OPSEC baseline.

Not yet complete or runtime-verified:

- A production f4lk-wm compositor or complete desktop session.
- Real-hardware session testing on Void Linux.
- GTK 3/4 application compatibility testing.
- X11 application testing through XWayland.
- Void Linux session packaging and login integration.
- Security review and repeatable performance benchmarks.

The experimental Smithay backend is a scaffold, not a production compositor. Niri owns compositor responsibilities; f4lk-wm should extend and package it rather than create a competing compositor state machine.

## Architecture

```text
                    f4lk-wm desktop
                           |
             +-------------+-------------+
             |                           |
       Grayman interface           Rust components
       Niri configuration          Portable layout core
       Void integration             Security profile
             |                           |
             +-------------+-------------+
                           |
                    Niri compositor
                           |
             +-------------+-------------+
             |                           |
       Native Wayland              XWayland bridge
       GTK / Qt / apps             X11 applications
```

The portable Rust core is separate from operating-system-specific integration. Linux desktop functionality is based on Niri. Windows and macOS are targets for reusable Rust libraries and tests only; this project does not currently provide native window managers or compositors for those platforms.

## Platform scope

| Platform | Current scope |
|---|---|
| Linux x86-64 | Niri-based Wayland desktop target; runtime validation pending |
| Linux ARM64 | Niri-based Wayland desktop target where upstream and hardware support permit |
| Void Linux + XFCE | Build and nested/safe testing target; XFCE should remain available for rollback |
| GTK 3 / GTK 4 | Native Wayland compatibility target; testing pending |
| X11 applications | XWayland compatibility target; testing pending |
| Windows x86-64 | Portable Rust core and tests only |
| macOS ARM64 / x86-64 | Portable Rust core and tests only |
| Android / Termux ARM64 | Core development and testing only; does not replace Android's system window manager |

Compatibility depends on upstream Niri, system libraries, drivers, portals, and application behavior. A target is not considered supported until it has been tested.

## Requirements

- Rust stable and Cargo
- Git
- For the Niri build: the native development libraries and tools listed in the [pinned upstream Niri documentation](https://github.com/niri-wm/niri/blob/v26.04/README.md)

## Build and test

Check the portable Rust core:

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo run -- --version
```

Build the pinned Niri source:

```sh
git submodule update --init --recursive
git submodule status -- vendor/niri
sh scripts/build-niri.sh
```

Build the experimental standalone backend separately (Linux/Unix development environment):

```sh
cargo build --manifest-path backend/Cargo.toml
cargo build --manifest-path backend/Cargo.toml --release
```

The backend commands compile an experimental scaffold; they do not produce a usable desktop compositor. Core checks do not validate a complete Niri session.

## Grayman configuration

The Niri configuration fragment is in [config/niri/grayman-layout.kdl](config/niri/grayman-layout.kdl).

To install it into your user configuration:

```sh
sh scripts/install-grayman-config.sh
```

The installer is designed to preserve existing Niri settings, validate the resulting configuration when Niri is available, and create a backup before changing the main configuration. Review the script before running it. Keep your existing XFCE session available until a separate Niri session has been tested and a rollback path is confirmed.

## Security and privacy

The project engineering baseline is to:

- Run as the logged-in user without root, setuid, or ambient capabilities.
- Ship no telemetry, analytics, remote-control service, or network listener by default.
- Keep local control interfaces permission-restricted.
- Avoid collecting keystrokes, clipboard contents, credentials, document paths, or sensitive window metadata.
- Make diagnostics opt-in and privacy-conscious.
- Avoid hidden persistence, process hiding, covert monitoring, and security-check bypasses.
- Track upstream fixes and review dependency advisories.

These are design goals, not a guarantee that the host, kernel, compositor, drivers, applications, or dependencies are vulnerability-free.

## Performance

“Lightweight” is a target, not a measured claim. The project intends to minimize resident processes and idle work, prefer system-provided components, and compare startup time, idle CPU, and memory use against unmodified Niri. No benchmark figures are claimed until repeatable measurements are available.

## Licensing and attribution

- f4lk-wm code: **GNU General Public License v3.0 only**.
- Niri v26.04: **GNU General Public License v3.0 or later**.

Preserve upstream copyright and license notices and comply with applicable GPL obligations when distributing modified or combined binaries. Do not imply endorsement by the Niri maintainers. Review the complete dependency license set before packaging.

## Documentation

- [Niri foundation](docs/NIRI-FOUNDATION.md)
- [Void Linux build and XFCE-safe testing](docs/VOID-LINUX.md)
- [Security policy](SECURITY.md)
- [OPSEC baseline](docs/OPSEC.md)
- [Grayman theme](docs/GRAYMAN-THEME.md)
- [Hybrid architecture notes](docs/HYBRID-DESIGN.md)
- [GTK compatibility plan](docs/GTK-COMPATIBILITY.md)
- [Experimental backend status](backend/README.md)

## Contributing

Contributions, testing, bug reports, accessibility improvements, and platform development are welcome. Please include reproducible steps and test results with bug reports.

Repository: https://github.com/j4s3ph4/f4lk-wm

---

Built in Rust by **f4lkN Studios**.
