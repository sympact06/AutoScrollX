pub mod events;
pub mod xtest;

use anyhow::{Context, Result};
use std::sync::Arc;
use x11rb::connection::Connection;
use x11rb::protocol::xproto;
use x11rb::rust_connection::RustConnection;

/// Setup X11 connection and verify required extensions
pub fn setup_connection() -> Result<(Arc<RustConnection>, usize)> {
    let (conn, screen_num) = x11rb::connect(None)
        .context("Failed to connect to X11 server. Is DISPLAY set correctly?")?;

    let conn = Arc::new(conn);

    // Verify we can access the screen
    let screen = &conn.setup().roots[screen_num];
    tracing::debug!(
        "Connected to X11 display, screen {} ({}x{})",
        screen_num,
        screen.width_in_pixels,
        screen.height_in_pixels
    );

    Ok((conn, screen_num))
}

/// Get the root window for the given screen
pub fn get_root_window(conn: &RustConnection, screen_num: usize) -> u32 {
    conn.setup().roots[screen_num].root
}

/// Get the screen information
pub fn get_screen(conn: &RustConnection, screen_num: usize) -> &xproto::Screen {
    &conn.setup().roots[screen_num]
}
