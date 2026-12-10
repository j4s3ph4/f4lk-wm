#![deny(unsafe_code)]

use std::error::Error;
use smithay::reexports::{
    calloop::EventLoop,
    wayland_server::Display,
};

struct BackendState;

fn main() -> Result<(), Box<dyn Error>> {
    let _event_loop: EventLoop<BackendState> = EventLoop::try_new()?;
    let _display: Display<BackendState> = Display::new()?;

    println!("f4lk-wm Wayland backend initialized.");
    println!("Nested rendering and client handling are the next implementation stage.");
    Ok(())
}
