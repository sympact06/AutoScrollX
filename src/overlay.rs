use anyhow::{Context, Result};
use cairo::{Context as CairoContext, Format, ImageSurface};
use std::sync::Arc;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{self, ConnectionExt};
use x11rb::rust_connection::RustConnection;

const OVERLAY_SIZE: u16 = 40;

/// Overlay window for showing the autoscroll anchor indicator
pub struct OverlayWindow {
    conn: Arc<RustConnection>,
    window: u32,
    pixmap: u32,
    gc: u32,
    screen_num: usize,
}

impl OverlayWindow {
    /// Create a new overlay window
    pub fn new(conn: Arc<RustConnection>, screen_num: usize) -> Result<Self> {
        let screen = &conn.setup().roots[screen_num];

        // Try to find ARGB visual for transparency
        let (visual, depth) = Self::find_argb_visual(screen)
            .unwrap_or((screen.root_visual, screen.root_depth));

        if depth == 32 {
            tracing::info!("Using ARGB visual for transparent overlay");
        } else {
            tracing::warn!("ARGB visual not available, overlay may not be transparent");
        }

        // Generate IDs
        let window = conn.generate_id()?;
        let colormap = conn.generate_id()?;
        let pixmap = conn.generate_id()?;
        let gc = conn.generate_id()?;

        // Create colormap for the visual
        xproto::create_colormap(
            &*conn,
            xproto::ColormapAlloc::NONE,
            colormap,
            screen.root,
            visual,
        )
        .context("Failed to create colormap")?;

        // Create the window (initially hidden)
        xproto::create_window(
            &*conn,
            depth,
            window,
            screen.root,
            0,
            0,
            OVERLAY_SIZE,
            OVERLAY_SIZE,
            0, // No border
            xproto::WindowClass::INPUT_OUTPUT,
            visual,
            &xproto::CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .colormap(colormap)
                .override_redirect(1) // Don't let window manager manage this
                .event_mask(xproto::EventMask::EXPOSURE),
        )
        .context("Failed to create overlay window")?;

        // Create pixmap for drawing
        xproto::create_pixmap(
            &*conn,
            depth,
            pixmap,
            window,
            OVERLAY_SIZE,
            OVERLAY_SIZE,
        )
        .context("Failed to create pixmap")?;

        // Create graphics context
        xproto::create_gc(
            &*conn,
            gc,
            pixmap,
            &xproto::CreateGCAux::new()
                .graphics_exposures(0),
        )
        .context("Failed to create GC")?;

        conn.flush().context("Failed to flush connection")?;

        let mut overlay = Self {
            conn,
            window,
            pixmap,
            gc,
            screen_num,
        };

        // Draw the initial overlay content
        overlay.draw()?;

        Ok(overlay)
    }

    /// Try to find an ARGB visual (32-bit with alpha channel)
    fn find_argb_visual(screen: &xproto::Screen) -> Option<(u32, u8)> {
        for depth in &screen.allowed_depths {
            if depth.depth == 32 {
                for visual in &depth.visuals {
                    if visual.class == xproto::VisualClass::TRUE_COLOR {
                        return Some((visual.visual_id, 32));
                    }
                }
            }
        }
        None
    }

    /// Draw the anchor indicator using Cairo
    fn draw(&mut self) -> Result<()> {
        // Create Cairo image surface
        let surface = ImageSurface::create(Format::ARgb32, OVERLAY_SIZE as i32, OVERLAY_SIZE as i32)
            .context("Failed to create Cairo surface")?;

        let ctx = CairoContext::new(&surface).context("Failed to create Cairo context")?;

        // Clear with full transparency
        ctx.set_source_rgba(0.0, 0.0, 0.0, 0.0);
        ctx.set_operator(cairo::Operator::Source);
        ctx.paint().context("Failed to paint background")?;

        // Draw the anchor indicator
        let center_x = OVERLAY_SIZE as f64 / 2.0;
        let center_y = OVERLAY_SIZE as f64 / 2.0;

        // Outer ring
        ctx.set_source_rgba(0.2, 0.4, 0.8, 0.8);
        ctx.set_line_width(2.5);
        ctx.arc(
            center_x,
            center_y,
            12.0,
            0.0,
            2.0 * std::f64::consts::PI,
        );
        ctx.stroke().context("Failed to stroke outer ring")?;

        // Inner crosshair (horizontal)
        ctx.set_line_width(2.0);
        ctx.move_to(center_x - 6.0, center_y);
        ctx.line_to(center_x + 6.0, center_y);
        ctx.stroke().context("Failed to stroke horizontal line")?;

        // Inner crosshair (vertical)
        ctx.move_to(center_x, center_y - 6.0);
        ctx.line_to(center_x, center_y + 6.0);
        ctx.stroke().context("Failed to stroke vertical line")?;

        // Center dot
        ctx.set_source_rgba(0.2, 0.4, 0.8, 1.0);
        ctx.arc(center_x, center_y, 2.5, 0.0, 2.0 * std::f64::consts::PI);
        ctx.fill().context("Failed to fill center dot")?;

        // Copy the surface data to X11 pixmap
        let data = surface.data().context("Failed to get surface data")?;
        let bytes: &[u8] = &data;

        // Put the image into the pixmap
        xproto::put_image(
            &*self.conn,
            xproto::ImageFormat::Z_PIXMAP,
            self.pixmap,
            self.gc,
            OVERLAY_SIZE,
            OVERLAY_SIZE,
            0,
            0,
            0,
            32,
            bytes,
        )
        .context("Failed to put image")?;

        self.conn.flush().context("Failed to flush connection")?;

        Ok(())
    }

    /// Show the overlay at the specified position
    pub fn show_at(&self, x: i32, y: i32) -> Result<()> {
        let screen = &self.conn.setup().roots[self.screen_num];

        // Center the overlay on the anchor point
        let win_x = (x - (OVERLAY_SIZE as i32 / 2)).max(0).min(screen.width_in_pixels as i32 - OVERLAY_SIZE as i32);
        let win_y = (y - (OVERLAY_SIZE as i32 / 2)).max(0).min(screen.height_in_pixels as i32 - OVERLAY_SIZE as i32);

        // Configure window position
        xproto::configure_window(
            &*self.conn,
            self.window,
            &xproto::ConfigureWindowAux::new().x(win_x).y(win_y),
        )
        .context("Failed to configure window position")?;

        // Copy pixmap to window
        xproto::copy_area(
            &*self.conn,
            self.pixmap,
            self.window,
            self.gc,
            0,
            0,
            0,
            0,
            OVERLAY_SIZE,
            OVERLAY_SIZE,
        )
        .context("Failed to copy pixmap to window")?;

        // Map (show) the window
        xproto::map_window(&*self.conn, self.window).context("Failed to map window")?;

        self.conn.flush().context("Failed to flush connection")?;

        tracing::debug!("Overlay shown at ({}, {})", win_x, win_y);

        Ok(())
    }

    /// Hide the overlay
    pub fn hide(&self) -> Result<()> {
        xproto::unmap_window(&*self.conn, self.window).context("Failed to unmap window")?;
        self.conn.flush().context("Failed to flush connection")?;
        tracing::debug!("Overlay hidden");
        Ok(())
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        // Clean up X11 resources
        let _ = xproto::free_gc(&*self.conn, self.gc);
        let _ = xproto::free_pixmap(&*self.conn, self.pixmap);
        let _ = xproto::destroy_window(&*self.conn, self.window);
        let _ = self.conn.flush();
        tracing::debug!("Overlay window destroyed");
    }
}
