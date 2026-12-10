# f4lk-wm

**A cross-platform Rust tiling engine and Linux Wayland compositor project.**

Inspired by *Serial Experiments Lain*: dark interfaces, terminal aesthetics,
network culture, and the Wired.

[![Build](https://github.com/j4s3ph4/f4lk-wm/actions/workflows/build.yml/badge.svg)](https://github.com/j4s3ph4/f4lk-wm/actions)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

## Vision

f4lk-wm is a modular window-management project written in Rust.

Its architecture separates the portable window-management core from
operating-system-specific display and input backends.

The long-term goal is to support native window management on multiple
desktop platforms without tying the core engine to one operating system.

## Current status

Early development — the portable layout engine is implemented and tested.

Implemented:
- Master + Stack tiling
- Monocle layout
- Column layout
- Configurable gaps
- Platform-independent geometry and placement
- Automated Rust tests

Planned:
- Smithay 0.7 Wayland frontend dependency (foundation; compositor implementation pending)
- Window lifecycle and focus management
- Workspaces and keyboard shortcuts
- Configuration and theming
- Lain-inspired graphical interface
- Additional native platform backends

## Platform strategy

| Platform | Intended support |
|---|---|
| Linux x86-64 | Native Wayland compositor |
| Linux ARM64 | Native Wayland compositor |
| Android / Termux ARM64 | Development and core testing |
| Windows x86-64 | Portable core and tests |
| macOS ARM64 / x86-64 | Portable core and tests |

**Important:** The current compositor backend is not implemented.
Windows and macOS support currently means the portable core is designed
to compile and run there, not that a native compositor is available.

Termux is a development environment, not a replacement for Android's
system window manager.

## Requirements

- Rust stable
- Cargo
- Git

## Build and test

```sh
cargo fmt --all -- --check
cargo test --all-targets
cargo build --release
cargo run
cargo run -- --version
```

## Architecture

```text
f4lk-wm
├── Core
│   ├── Layout engine
│   ├── Window geometry
│   └── Workspace logic
│
├── Platform backends
│   ├── Linux / Wayland
│   ├── Windows (planned)
│   └── macOS (planned)
│
└── Interface
    ├── Lain theme
    └── Configuration
```

The core should remain independent of platform-specific windowing libraries.
Platform backends will be isolated behind interfaces.

## License

GNU General Public License v3.0 only.
See [LICENSE](LICENSE).

## Contributing

Contributions, testing, bug reports, and platform development are welcome.

The project is developed in public at
https://github.com/j4s3ph4/f4lk-wm
