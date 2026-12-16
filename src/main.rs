#![forbid(unsafe_code)]

use f4lk_wm::{Layout, NAME, Rect, VERSION, arrange};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("{NAME} {VERSION}");
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--debug") {
        #[cfg(feature = "debug-logging")]
        f4lk_wm::debug::init_debug_logging()?;

        #[cfg(not(feature = "debug-logging"))]
        eprintln!("Debug logging is not compiled in. Rebuild with --features debug-logging.");
    }

    println!("\x1b[90m┌─ F4LK-WM // GRAYMAN ─────────────────┐\x1b[0m");
    println!("\x1b[90m│\x1b[0m Portable window-management core    \x1b[90m│\x1b[0m");
    println!("\x1b[90m└────────────────────────────────────┘\x1b[0m");

    let screen = Rect {
        x: 0,
        y: 0,
        width: 1200,
        height: 800,
    };
    let demo_windows = [1, 2, 3];
    let placements = arrange(&demo_windows, screen, Layout::MasterStack, 8);

    println!("Layout: Master + Stack");
    for placement in placements {
        println!(
            "Window {} => x:{} y:{} width:{} height:{}",
            placement.window,
            placement.rect.x,
            placement.rect.y,
            placement.rect.width,
            placement.rect.height
        );
    }

    println!("\nPortable core demo complete. The separate Smithay backend remains experimental.");
    println!("See the repository README for supported platforms and backend limitations.");
    Ok(())
}
