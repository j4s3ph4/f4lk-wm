#![deny(unsafe_code)]

use std::{
    error::Error,
    sync::Arc,
    time::Duration,
};

use smithay::{
    delegate_compositor,
    reexports::{
        calloop::EventLoop,
        wayland_server::{
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::wl_surface::WlSurface,
            Client, Display,
        },
    },
    wayland::{
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        socket::ListeningSocketSource,
    },
};

struct BackendState {
    compositor_state: CompositorState,
}

impl CompositorHandler for BackendState {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(
        &self,
        client: &'a Client,
    ) -> &'a CompositorClientState {
        match client.get_data::<ClientState>() {\n            Some(client_state) => &client_state.compositor_state,\n            None => std::process::abort(),\n        }
    }

    fn commit(&mut self, _surface: &WlSurface) {
        // Surface lifecycle and rendering are implemented in later milestones.
    }
}

impl AsMut<CompositorState> for BackendState {
    fn as_mut(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }
}

delegate_compositor!(BackendState);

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
    clients: Vec<Client>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let display = Display::<BackendState>::new()?;
    let display_handle = display.handle();
    let mut state = BackendState {
        compositor_state: CompositorState::new::<BackendState>(&display_handle),
    };

    let mut event_loop = EventLoop::<Runtime>::try_new()?;
    let socket = ListeningSocketSource::new_auto()?;
    let mut runtime = Runtime {
        display,
        clients: Vec::new(),
    };

    event_loop.handle().insert_source(socket, |stream, _, runtime| {
        match runtime
            .display
            .handle()
            .insert_client(stream, Arc::new(ClientState::default()))
        {
            Ok(client) => runtime.clients.push(client),
            Err(error) => eprintln!("f4lk-wm: rejected Wayland client: {error}"),
        }
    })?;

    let socket_name = std::env::var("WAYLAND_DISPLAY")
        .unwrap_or_else(|_| "managed by Smithay socket source".to_owned());
    println!("f4lk-wm Wayland socket initialized ({socket_name}).");
    println!("Available protocol: wl_compositor; shell, input, outputs and rendering are not implemented.");

    loop {
        event_loop.dispatch(Duration::from_millis(16), &mut runtime)?;
        runtime.display.dispatch_clients(&mut state)?;
        runtime.display.flush_clients()?;
    }
}
