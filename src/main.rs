#![forbid(unsafe_code)]

use f4lk_wm::{Layout, NAME, Rect, VERSION, arrange};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("{NAME} {VERSION}");
        return;
    }

    println!("\x1b[36m┌─ F4LK-WM // WIRED ──────────────────┐\x1b[0m");
    println!("\x1b[36m│\x1b[0m Serial Experiments Lain edition    \x1b[36m│\x1b[0m");
    println!("\x1b[36m└────────────────────────────────────┘\x1b[0m");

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

    println!("\nCore engine running. Wayland compositor backend is the next milestone.");
}
