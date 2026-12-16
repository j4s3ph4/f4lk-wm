//! Opt-in, privacy-conscious diagnostics.
//!
//! No client titles, paths, clipboard data, keystrokes, or environment values
//! are emitted by this module.

use std::error::Error;

/// Initialize structured diagnostics for explicit debug sessions only.
///
/// Set `F4LK_LOG` to a tracing filter such as `debug` or
/// `f4lk_wm=trace`. Invalid/missing filters fall back to `info`.
pub fn init_debug_logging() -> Result<(), Box<dyn Error + Send + Sync>> {
    let filter = tracing_subscriber::EnvFilter::try_from_env("F4LK_LOG")
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_level(true)
        .with_writer(std::io::stderr)
        .try_init()?;

    tracing::info!(event = "debug_session_started");
    Ok(())
}
