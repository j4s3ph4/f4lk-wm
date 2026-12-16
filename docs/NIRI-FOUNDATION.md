# Niri Foundation: Lightweight and Secure f4lk-wm

## Upstream foundation

f4lk-wm now tracks [Niri](https://github.com/niri-wm/niri) as a Git submodule at `vendor/niri`.

- Upstream release: **v26.04**
- Pinned upstream commit: `8ed0da44d974c32c6877d2f4630c314da0717ecb`
- Upstream repository: https://github.com/niri-wm/niri
- Pin type: exact Git commit, not a floating branch.

The pin is deliberately on a published stable release rather than the upstream development branch. Update it only through a reviewed commit that records the new upstream release and passes build/runtime checks.

This is an upstream submodule integration, **not a separately owned GitHub fork**. The Niri source is fetched by Git when the submodule is initialized; it is not duplicated into the f4lk-wm repository.

## Fetch and build

From the f4lk-wm repository root:

```sh
git submodule update --init --recursive
git submodule status -- vendor/niri
sh scripts/build-niri.sh
```

The build script verifies the exact pinned commit before invoking Cargo. It builds upstream Niri without patching or replacing upstream source:

```sh
cargo build --release --manifest-path vendor/niri/Cargo.toml
```

Use the upstream [Niri build instructions](https://github.com/niri-wm/niri/blob/v26.04/README.md) for distribution-specific native development libraries and runtime dependencies. A successful Rust build alone does not prove that the compositor can start on a particular graphics stack.

## Product direction

Use Niri for the compositor responsibilities:
- Wayland protocol handling and surface lifecycle.
- Output discovery, input, rendering, and window management.
- Scrollable tiling and workspaces.
- XWayland integration for legacy X11 clients.

Keep f4lk-wm focused on:
- Grayman/Wired graphite identity and user-facing defaults.
- Lightweight, understandable configuration.
- Void Linux session integration and packaging.
- Privacy/security policy, documentation, and optional extensions.
- Reuse of portable f4lk-wm code only where it does not duplicate or conflict with Niri's own state and layout system.

GTK is an application toolkit, not a compositor dependency to bundle into the WM. Test GTK 3/4 applications using native Wayland first and XWayland where necessary.

## Lightweight profile

- Do not bundle a full desktop environment or unrelated applications.
- Do not add resident agents, telemetry, analytics, or remote-control services.
- Prefer distro-provided GTK, portals, fonts, and XWayland components.
- Keep optional compositor features disabled unless required by the user.
- Avoid background polling; use the upstream event-driven compositor.
- Measure idle CPU, resident memory, startup time, and workload behavior before publishing performance claims.

A lightweight profile must not remove security updates or break essential desktop integration merely to reduce dependency counts.

## Security baseline

- Run as the logged-in unprivileged user; no root, setuid, or ambient capabilities for normal operation.
- Use Niri's supported Wayland runtime/socket handling; do not add TCP listeners.
- Keep IPC local and permission-restricted.
- Do not log keystrokes, clipboard contents, credentials, document paths, or sensitive window metadata.
- Keep diagnostics opt-in and privacy-safe.
- No hidden persistence, process hiding, covert monitoring, or security-check bypasses.
- Track upstream Niri releases and security fixes; audit downstream changes and dependency updates.
- Keep installation reversible and test in a nested session before changing a user's login session.

These are engineering requirements, not a guarantee against vulnerabilities in the host, kernel, drivers, compositor, or applications.

## Licensing and attribution

The existing f4lk-wm code is GPL-3.0-only. Niri v26.04 is GPL-3.0-or-later. Preserve the Niri submodule's license and copyright notices and comply with the applicable GPL obligations for any combined or modified distribution. Do not imply endorsement by Niri's maintainers.

Review the complete dependency license set before packaging or redistributing binaries.

## Validation gates

The following must pass before f4lk-wm can be called a usable desktop:

1. Build the pinned upstream source on the target Void Linux release.
2. Run Niri in a nested session as an unprivileged user.
3. Verify native Wayland window lifecycle, focus, workspaces, outputs, keyboard, pointer, and rendering.
4. Verify XWayland applications and GTK 3/4 behavior.
5. Test portals, screen capture permissions, clipboard behavior, and accessibility.
6. Audit services, sockets, permissions, logs, configuration parsing, and dependencies.
7. Measure idle and workload CPU/RAM against unmodified Niri.
8. Package a separate session entry with a documented rollback; do not overwrite XFCE.
9. Keep CI green and publish the exact upstream pin and downstream patch list.

## Current status

**Implemented:** Niri v26.04 is pinned as a submodule; the build script verifies the pin; the Grayman KDL profile and a user-level installer are committed. The installer uses Niri's include support, preserves existing configuration, validates with `niri validate` when available, and creates a rollback backup. CI builds the pinned Niri binary and validates the profile.

**Not yet verified:** the latest full CI workflow is still in progress; no complete green run is claimed. The desktop has not been runtime-tested on Void Linux hardware. GTK 3/4 and XWayland applications, portal behavior, login/session integration, security audit, performance benchmarks, and release packaging remain open. Do not describe f4lk-wm as a completed or production-ready compositor yet.
