# f4lk-wm backend crate

This crate is the Linux-only Smithay integration boundary for f4lk-wm. It is intentionally separate from the platform-neutral policy engine in the repository root.

## Current implementation status

**Early protocol foundation — not a usable desktop compositor.**

The executable validates `XDG_RUNTIME_DIR` before creating a socket. It requires an absolute normalized path, rejects symlinked runtime directories, checks that the directory belongs to the effective user and has private `0700` permissions, and refuses to run as root. It sets a restrictive process umask before Smithay creates the Wayland socket and lock file.

The server creates a Smithay display, registers `wl_compositor` and `xdg_wm_base`, publishes an automatically selected Wayland listening socket through calloop, accepts clients, and dispatches/flushes protocol requests. It sends initial configure events for toplevels and popups and tracks their surface handles. Accepted client handles are not copied into a second unbounded collection; the display manages protocol-side client lifetime.

It does not yet map, position, focus, or present client surfaces. It does not:

- implement output-aware xdg-shell positioning, popup grabs, or full window lifecycle handling;
- create outputs or render/present client buffers;
- create seats or process keyboard, pointer, or touch input;
- map native Wayland surfaces into the shared `WindowManager`;
- launch XWayland or implement the XWM lifecycle;
- start a desktop session or replace an existing window manager.

A successful compile only validates the scaffold and dependency configuration. It does not establish runtime desktop compatibility.

## Build checks

From the repository root:

```sh
cargo check --manifest-path backend/Cargo.toml
cargo check --manifest-path backend/Cargo.toml --features xwayland
cargo check --manifest-path backend/Cargo.toml --features nested-winit
cargo check --manifest-path backend/Cargo.toml --features nested-x11
```

Feature flags are opt-in:

- `xwayland`: enables Smithay's XWayland support.
- `nested-winit`: enables the Winit nested development backend.
- `nested-x11`: enables the nested X11 backend and XWayland feature.

The nested X11 backend is not a standalone X11 window manager. A standalone X11 session would require a separate adapter and session path.

## Implementation order

1. Complete xdg-shell configure/ack, popup positioning, and surface lifecycle.
2. Implement seat capabilities and keyboard/pointer focus transitions.
3. Add output discovery, rendering, buffer import, and presentation.
4. Adapt Smithay surface lifecycle events into the shared core window/workspace model.
5. Add XWayland process startup, socket handling, and XWM callbacks.
6. Add integration tests with nested backends and real GTK 3/4 clients.
7. Add DRM/udev session support, packaging, and release validation only after the nested path is stable.

## Security constraints

- Run as the logged-in unprivileged user; never root or setuid.
- Validate runtime directory type, canonical path, ownership, and permissions before creating sockets.
- Apply a restrictive `077` umask before socket and lock-file creation.
- Do not expose control or diagnostic endpoints over TCP.
- Treat client metadata and protocol payloads as untrusted.
- Bound client-controlled sizes and resource use.
- Keep logs free of titles, paths, clipboard contents, keystrokes, credentials, and client buffers.
- Keep capture, remote control, and input monitoring disabled unless explicitly requested and visibly indicated.

See the root [OPSEC baseline](../docs/OPSEC.md) and [security policy](../SECURITY.md).
