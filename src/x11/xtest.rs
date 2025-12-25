use crate::scroll::ScrollEvent;
use anyhow::{Context, Result};
use std::sync::Arc;
use x11rb::connection::Connection;
use x11rb::protocol::{xproto, xtest};
use x11rb::rust_connection::RustConnection;

/// XTest-based scroll injector
pub struct ScrollInjector {
    conn: Arc<RustConnection>,
}

impl ScrollInjector {
    /// Create a new scroll injector and verify XTest extension
    pub fn new(conn: Arc<RustConnection>) -> Result<Self> {
        // Query XTest extension version
        let version = xtest::get_version(&*conn, 2, 2)
            .context("Failed to query XTest version")?
            .reply()
            .context("Failed to receive XTest version reply")?;

        tracing::info!(
            "XTest version: {}.{}",
            version.major_version,
            version.minor_version
        );

        if version.major_version < 2 {
            anyhow::bail!(
                "XTest version 2.0 or higher required, got {}.{}",
                version.major_version,
                version.minor_version
            );
        }

        Ok(Self { conn })
    }

    /// Inject a single scroll up event (Button 4)
    pub fn scroll_up(&self) -> Result<()> {
        self.inject_button(4)
    }

    /// Inject a single scroll down event (Button 5)
    pub fn scroll_down(&self) -> Result<()> {
        self.inject_button(5)
    }

    /// Inject a button press and release
    fn inject_button(&self, button: u8) -> Result<()> {
        // Send button press
        xtest::fake_input(
            &*self.conn,
            xproto::BUTTON_PRESS_EVENT,
            button,
            x11rb::CURRENT_TIME,
            x11rb::NONE,
            0,
            0,
            0,
        )
        .context("Failed to inject button press")?;

        // Send button release
        xtest::fake_input(
            &*self.conn,
            xproto::BUTTON_RELEASE_EVENT,
            button,
            x11rb::CURRENT_TIME,
            x11rb::NONE,
            0,
            0,
            0,
        )
        .context("Failed to inject button release")?;

        self.conn
            .flush()
            .context("Failed to flush X11 connection")?;

        Ok(())
    }

    /// Inject multiple scroll events
    pub fn inject_scrolls(&self, events: &[ScrollEvent]) -> Result<()> {
        for event in events {
            match event {
                ScrollEvent::Up => self.scroll_up()?,
                ScrollEvent::Down => self.scroll_down()?,
            }
        }
        Ok(())
    }
}
