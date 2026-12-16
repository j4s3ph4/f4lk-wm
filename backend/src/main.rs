#![deny(unsafe_code)]

use std::{
    error::Error,
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Component, PathBuf},
    sync::Arc,
    time::Duration,
};

use smithay::{
    delegate_compositor, delegate_seat, delegate_xdg_shell,
    reexports::{
        calloop::EventLoop,
        wayland_server::{
            Client, Display,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::{wl_seat, wl_surface::WlSurface},
        },
    },
    input::{Seat, SeatHandler, SeatState},
    utils::Serial,
    wayland::{
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        socket::ListeningSocketSource,
    },
};

fn validate_runtime_dir() -> Result<PathBuf, Box<dyn Error>> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "XDG_RUNTIME_DIR is not set"))?;

    if !runtime_dir.is_absolute()
        || runtime_dir
            .components()
            .any(|component| component == Component::ParentDir)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "XDG_RUNTIME_DIR must be an absolute, normalized path",
        )
        .into());
    }

    let metadata = fs::symlink_metadata(&runtime_dir)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "XDG_RUNTIME_DIR must be a real directory, not a symlink",
        )
        .into());
    }

    let canonical_dir = fs::canonicalize(&runtime_dir)?;
    if canonical_dir != runtime_dir {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "XDG_RUNTIME_DIR must not contain symlinked path components",
        )
        .into());
    }

    let current_uid = rustix::process::geteuid().as_raw();
    if metadata.uid() != current_uid {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "XDG_RUNTIME_DIR is not owned by the effective user",
        )
        .into());
    }

    let mode = metadata.mode() & 0o777;
    if mode & 0o077 != 0 || mode & 0o700 != 0o700 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "XDG_RUNTIME_DIR must have private 0700 permissions",
        )
        .into());
    }

    if rustix::process::geteuid().is_root() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "f4lk-wm must not run as root",
        )
        .into());
    }

    Ok(runtime_dir)
}

struct BackendState {
    compositor_state: CompositorState,
    seat_state: SeatState<Self>,
    xdg_shell_state: XdgShellState,
}

impl CompositorHandler for BackendState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        // Every client is inserted below with ClientState. A missing value is
        // an internal invariant violation, not recoverable client input.
        match client.get_data::<ClientState>() {
            Some(client_state) => &client_state.compositor_state,
            None => std::process::abort(),
        }
    }

    fn commit(&mut self, _surface: &WlSurface) {
        // Buffer import, surface mapping and rendering are not implemented yet.
    }
}

impl AsMut<CompositorState> for BackendState {
    fn as_mut(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }
}

impl XdgShellHandler for BackendState {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        // Send the mandatory initial configure. Surface tracking is deferred
        // until mapping, output placement and destruction handling exist.
        let _ = surface.send_configure();
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        // Configure protocol state only; positioning and grabs need outputs
        // and an input seat, neither of which exists in this scaffold.
        let _ = surface.send_configure();
    }

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {
        // Interactive popup grabs require the not-yet-implemented input seat.
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        _positioner: PositionerState,
        token: u32,
    ) {
        let _ = surface.send_repositioned(token);
    }
}

impl SeatHandler for BackendState {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}
}

delegate_compositor!(BackendState);
delegate_seat!(BackendState);
delegate_xdg_shell!(BackendState);

#[derive(Default)]
struct ClientState {
    compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

struct Runtime {
    display: Display<BackendState>,
}

fn main() -> Result<(), Box<dyn Error>> {
    validate_runtime_dir()?;

    // Smithay creates both the socket and lock file. Apply a restrictive
    // umask before either filesystem entry becomes visible.
    let _ = rustix::process::umask(rustix::fs::Mode::from_bits_truncate(0o077));

    let display = Display::<BackendState>::new()?;
    let display_handle = display.handle();
    let mut state = BackendState {
        compositor_state: CompositorState::new::<BackendState>(&display_handle),
        seat_state: SeatState::new(),
        xdg_shell_state: XdgShellState::new::<BackendState>(&display_handle),
    };

    let mut event_loop = EventLoop::<Runtime>::try_new()?;
    let socket = ListeningSocketSource::new_auto()?;
    let mut runtime = Runtime { display };

    event_loop
        .handle()
        .insert_source(socket, |stream, _, runtime| {
            if let Err(error) = runtime
                .display
                .handle()
                .insert_client(stream, Arc::new(ClientState::default()))
            {
                eprintln!("f4lk-wm: rejected Wayland client: {error}");
            }
        })?;

    println!("f4lk-wm Wayland socket initialized.");
    println!("Protocols: wl_compositor and xdg_wm_base.");
    println!("Window presentation, input, outputs and rendering are not implemented.");

    loop {
        event_loop.dispatch(Duration::from_millis(16), &mut runtime)?;
        runtime.display.dispatch_clients(&mut state)?;
        runtime.display.flush_clients()?;
    }
}
