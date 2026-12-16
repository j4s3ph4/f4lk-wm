# f4lk-wm v0.1.0-alpha.1 — Release draft

> **Status: draft only. Not published.** This document is a release-note candidate, not a claim that the project is ready for general installation.

## Overview

This alpha milestone records the transition from the experimental in-house Smithay compositor scaffold toward an upstream Niri-based Wayland desktop foundation. It establishes a pinned upstream source, a Grayman configuration profile, a cautious user-level installer, and CI validation.

## Included

- Niri v26.04 pinned as a Git submodule at `vendor/niri`.
- Build script verifies the pinned upstream revision before invoking Cargo.
- Grayman graphite Niri configuration fragment.
- User-level installer that preserves existing configuration, validates with `niri validate` when available, and creates a rollback backup.
- Void Linux + XFCE build and safe nested-testing documentation.
- CI jobs for portable Rust checks, pinned Niri build/version verification, KDL validation, and shell syntax.
- Updated architecture, security, OPSEC, compatibility, and migration documentation.

## Compatibility scope

- Linux Wayland desktop is the intended compositor target.
- X11 applications are expected to use Niri's xwayland-satellite integration; runtime validation remains outstanding.
- GTK 3/4 native Wayland compatibility is a target, not yet certified by this project.
- Windows, macOS, and Android/Termux are limited to portable Rust-core development/testing; they are not native compositor targets.

## Known limitations

- No complete f4lk-wm desktop session package is provided.
- Void Linux hardware/session validation has not been completed.
- GTK, XWayland, portals, audio, notifications, input, suspend/resume, and multi-monitor behavior still require runtime testing.
- No security audit or reproducible performance benchmark is claimed.
- The old Smithay backend scaffold is experimental and is not a production compositor.

## Before publication

Do not publish this alpha until the following are complete:

1. CI for the exact release commit passes on all required runners.
2. Niri builds successfully on the intended target hardware.
3. Void Linux nested-session and rollback tests pass.
4. GTK 3/4 and XWayland applications are exercised.
5. Licensing and dependency notices are reviewed.
6. Security review and installation documentation are checked.

## Licensing

f4lk-wm code is GPL-3.0-only. Niri is GPL-3.0-or-later. Preserve upstream notices and satisfy applicable license obligations when distributing combined or modified binaries.
