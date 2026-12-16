#![forbid(unsafe_code)]

pub mod layout;
pub mod platform;
pub mod theme;

#[cfg(feature = "debug-logging")]
pub mod debug;

pub use layout::{Layout, Placement, Rect, arrange};
pub use platform::{
    ClientProtocol, ManagedWindow, PlatformBackend, WindowId, WindowManager, Workspace,
    WorkspaceId,
};

pub const NAME: &str = "f4lk-wm";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
