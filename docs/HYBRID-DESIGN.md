# f4lk-wm hybrid Linux architecture

## Design decision

f4lk-wm is a native Wayland compositor with X11 application compatibility.
It is not two independent window managers merged into one process.

- Wayland clients connect directly to the compositor.
- X11 clients connect to an XWayland server managed by the compositor.
- Both client types are represented in one internal window model and use the
  same workspace, focus, layout, tiling, and rule engine.
- Smithay provides compositor protocol/backend primitives. f4lk-wm owns the
  policy and desktop behavior.

## Protocol and backend distinction

XWayland is the compatibility server that allows legacy X11 applications to
run inside a Wayland session. It is not the same thing as running f4lk-wm as
an X11 window manager.

Smithay's `backend_x11` feature runs the compositor as a nested X11 client
for development/testing. It is not an X11 root-window manager backend.
A standalone X11 session would require a separate X11 window-manager adapter
(for example, based on x11rb) and a different session startup path.

## Feature flags

Root package:

- `wayland-compositor`: Smithay Wayland compositor dependencies.
- `xwayland`: Wayland compositor plus Smithay's XWayland integration helpers.
- `nested-compositor`: nested Winit development backend.
- `nested-x11`: nested X11 development backend plus XWayland support.

Backend package exposes matching feature boundaries. Features are opt-in so
the portable core remains buildable on Windows, macOS, and Android/Termux.

## Implementation sequence

1. Keep protocol-neutral window/workspace/layout state in the shared core.
2. Implement Smithay Wayland surface lifecycle and map each surface to a
   stable core WindowId.
3. Spawn XWayland and implement Smithay's X11Wm/XwmHandler lifecycle.
4. Map each X11Surface into the same core WindowId/window model as Wayland.
5. Route focus, configure, close, move, and workspace operations through the
   shared policy layer.
6. Add nested X11 integration tests and then a DRM/udev production session.
7. If a standalone X11 session is still desired, add an independent x11rb
   adapter; do not confuse it with XWayland.

## Runtime requirements

X11 application compatibility requires the system XWayland executable to be
installed. The compositor must provide a valid Wayland socket and implement
the X11 window-manager callbacks. Merely enabling the Cargo feature does not
start XWayland or provide a complete compositor.
