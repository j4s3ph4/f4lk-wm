# Niri Foundation: Lightweight and Secure f4lk-wm

## Decision

Use [Niri](https://github.com/niri-wm/niri) as the upstream compositor foundation instead of implementing a complete Wayland compositor from scratch. Niri is a Rust Wayland compositor built on Smithay. Keep f4lk-wm's portable layout/workspace concepts, Grayman visual identity, configuration goals, and security policy as the downstream product layer.

This is a migration decision and implementation specification. It does not claim that Niri has already been imported into this repository or that f4lk-wm is currently a usable Niri fork.

## Upstream and licensing

- Upstream: https://github.com/niri-wm/niri
- Preserve all upstream copyright notices, license files, attribution, and required source-distribution notices.
- Audit the exact upstream revision and license before importing or modifying code.
- Keep downstream changes in small, reviewable commits and document their origin.
- Do not copy code from unrelated projects without checking compatibility and attribution requirements.

## Target architecture

1. **Compositor foundation:** Niri owns Wayland protocol handling, output discovery, input, rendering, surface lifecycle, window rules, and XWayland integration.
2. **f4lk-wm product layer:** Grayman theme, sensible defaults, user configuration, workspace policy, documentation, Void Linux packaging, and optional extensions.
3. **Portable Rust core:** Retain only reusable layout/geometry/state code that can be integrated without duplicating Niri's compositor state or fighting its layout model. Prefer upstream Niri behavior where responsibilities overlap.
4. **Compatibility:** Native Wayland clients first; X11 applications through Niri's XWayland support. GTK 3/4 compatibility should be verified with actual applications, not assumed.
5. **Platform scope:** The compositor target is Linux. Windows/macOS/Android support, if retained, applies to independent libraries or tools, not to the Linux compositor.

## Lightweight profile

- Start from Niri's minimal session and configuration.
- Avoid shipping a desktop environment, bundled browser, background indexer, telemetry agent, or always-on daemon.
- Keep optional features disabled unless the user enables them.
- Prefer distro-provided GTK, portals, fonts, and XWayland packages instead of bundling duplicate runtimes.
- Avoid polling loops; use event-driven compositor facilities.
- Keep startup services and dependencies minimal.
- Measure idle and workload memory/CPU before making performance claims.

## Security baseline

- Run as the logged-in unprivileged user; never require root, setuid, or ambient capabilities for normal operation.
- Use the compositor's established Wayland socket/runtime-directory handling; reject unsafe runtime paths and never expose a TCP control socket by default.
- Keep IPC local, permission-restricted, and disabled or minimized when not needed.
- No telemetry, analytics, remote control, hidden persistence, or covert monitoring by default.
- Do not log keystrokes, clipboard contents, credentials, full window titles, or sensitive paths.
- Validate configuration and bound resource-consuming inputs.
- Keep debug logging opt-in, local, and privacy-safe.
- Preserve upstream security fixes; track upstream releases and review security advisories.
- Do not weaken protocol isolation or disable security checks to improve compatibility.

## Implementation sequence

1. Import or fork Niri at a recorded, reviewed upstream commit into a dedicated downstream branch/repository.
2. Build and run unmodified upstream Niri first; record toolchain, dependency, and runtime requirements.
3. Apply a minimal Grayman theme and configuration defaults without changing compositor internals.
4. Port f4lk-wm-specific layouts only where they provide a real benefit and can be maintained without duplicating Niri functionality.
5. Add optional GTK theme integration and verify GTK 3/4 applications on native Wayland and XWayland.
6. Add Void Linux session/package instructions and a reversible test installation.
7. Run formatting, tests, clippy, dependency/license audits, and nested Wayland runtime tests.
8. Benchmark idle memory/CPU and common workloads against unmodified Niri.

## Acceptance criteria

- Starts as an unprivileged user in a nested test session before any host-session installation.
- Wayland clients map, resize, focus, move between workspaces, and close correctly.
- XWayland clients work when the optional XWayland dependency is installed.
- GTK 3 and GTK 4 test applications work on the intended protocol paths.
- No telemetry or network listener is introduced by downstream code.
- No new unsafe Rust is added by f4lk-wm downstream code without a documented, reviewed justification.
- CI is green; Void XFCE test instructions include rollback.
- Performance claims are backed by repeatable measurements.

## Current status

The existing f4lk-wm repository is still an experimental portable Rust core and Smithay backend. Creating this document does not import Niri, replace the current backend, or make the compositor production-ready. The actual upstream import/fork and integration remain the next implementation milestone.
