#![forbid(unsafe_code)]

pub mod layout;

pub use layout::{Layout, Placement, Rect, arrange};

pub const NAME: &str = "f4lk-wm";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
