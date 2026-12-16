# GTK application compatibility

## Compatibility model

GTK is an application toolkit, not a window-system protocol or compositor
backend. f4lk-wm should not link GTK into the compositor merely to display GTK
applications. Compatibility comes from implementing the Wayland protocols
used by GTK's GDK backend and from providing XWayland for GTK applications
running with the X11 backend.

## GTK on native Wayland

GTK 3 and GTK 4 applications can use their GDK Wayland backend when the
compositor provides the protocols they require. The compositor implementation
must progressively cover:

- `wl_compositor`, `wl_shm`, `wl_seat`, and `wl_output`
- `xdg_wm_base` / xdg-shell roles and configure/acknowledge lifecycle
- keyboard, pointer, and touch input with correct focus transitions
- shared-memory buffers and, when supported, linux-dmabuf buffers
- clipboard and data-device protocols with appropriate isolation
- optional decoration negotiation; GTK applications may draw their own
  client-side decorations

GTK apps may be launched with `GDK_BACKEND=wayland` to request native
Wayland. This is an application-side selection, not proof that f4lk-wm
implements every required protocol.

## GTK through XWayland

GTK applications can also use their X11 GDK backend through XWayland.
Install the distribution's XWayland package and implement the Smithay
XWayland/XWM lifecycle before advertising this as runtime-supported.
Use `GDK_BACKEND=x11` to request the X11 backend when testing.

Do not set a global `GDK_BACKEND` in the user's shell profile by default:
applications may need a different backend, and forcing one can break remote
sessions or existing desktops.

## Testing matrix

Test both GTK major versions where available, with at least:

1. GTK 3 app using native Wayland.
2. GTK 4 app using native Wayland.
3. GTK 3 app through XWayland.
4. GTK 4 app through XWayland.
5. Clipboard, drag-and-drop, fractional scaling, HiDPI, multi-monitor,
   keyboard shortcuts, client-side decorations, and app shutdown.
6. File chooser portals and screen-capture portals, verifying consent UI and
   that no capture starts silently.

## Current project status

This change documents and establishes the compatibility target. The current
Smithay backend is still a minimal display/event-loop scaffold: it does not yet
implement xdg-shell, seat/input, output, buffer presentation, XWayland startup,
or a usable desktop session. GTK applications are therefore **not yet
runtime-supported by f4lk-wm**. No GTK dependency has been added to the
compositor because it is not required for hosting GTK clients.
