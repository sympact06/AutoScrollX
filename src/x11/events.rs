use anyhow::{Context, Result};
use std::sync::Arc;
use x11rb::connection::Connection;
use x11rb::protocol::xinput;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

/// Action from a button event
#[derive(Debug, Clone, Copy)]
pub enum ButtonAction {
    Press { x: i32, y: i32 },
    Release { x: i32, y: i32 },
}

/// XI2 event capture handler
pub struct EventCapture {
    conn: Arc<RustConnection>,
    screen_num: usize,
}

impl EventCapture {
    /// Create a new event capture handler and initialize XInput2
    pub fn new(conn: Arc<RustConnection>, screen_num: usize) -> Result<Self> {
        // Query XInput2 version
        let version = xinput::xi_query_version(&*conn, 2, 1)
            .context("Failed to query XInput2 version")?
            .reply()
            .context("Failed to receive XInput2 version reply")?;

        tracing::info!(
            "XInput2 version: {}.{}",
            version.major_version,
            version.minor_version
        );

        if version.major_version < 2 {
            anyhow::bail!(
                "XInput2 version 2.1 or higher required, got {}.{}",
                version.major_version,
                version.minor_version
            );
        }

        let capture = Self { conn, screen_num };
        capture.register_raw_events()?;

        Ok(capture)
    }

    /// Register for XI2 raw input events
    fn register_raw_events(&self) -> Result<()> {
        let root = super::get_root_window(&self.conn, self.screen_num);

        // Create event mask for raw button and motion events
        let mask = xinput::XIEventMask {
            deviceid: xinput::Device::ALL_MASTER.into(),
            mask: vec![
                xinput::XIEventMask::RAW_BUTTON_PRESS
                    | xinput::XIEventMask::RAW_BUTTON_RELEASE
                    | xinput::XIEventMask::RAW_MOTION,
            ],
        };

        xinput::xi_select_events(&*self.conn, root, &[mask])
            .context("Failed to select XInput2 events")?;

        self.conn
            .flush()
            .context("Failed to flush X11 connection")?;

        tracing::info!("Registered for XInput2 raw events");

        Ok(())
    }

    /// Check if the event is a middle button press or release
    /// Returns Some(ButtonAction) if it's a middle button event, None otherwise
    pub fn is_middle_button(&self, event: &Event) -> Option<ButtonAction> {
        match event {
            Event::XinputRawButtonPress(e) if e.detail == 2 => {
                // Middle button is button 2 in X11
                // Note: Raw events don't have window-relative coordinates
                // We'll track pointer position separately via motion events
                tracing::debug!("Middle button press detected");
                Some(ButtonAction::Press { x: 0, y: 0 })
            }
            Event::XinputRawButtonRelease(e) if e.detail == 2 => {
                tracing::debug!("Middle button release detected");
                Some(ButtonAction::Release { x: 0, y: 0 })
            }
            _ => None,
        }
    }

    /// Query the current pointer position
    pub fn query_pointer(&self) -> Result<(i32, i32)> {
        let root = super::get_root_window(&self.conn, self.screen_num);

        let reply = x11rb::protocol::xproto::query_pointer(&*self.conn, root)
            .context("Failed to query pointer")?
            .reply()
            .context("Failed to receive pointer query reply")?;

        Ok((reply.root_x as i32, reply.root_y as i32))
    }
}
