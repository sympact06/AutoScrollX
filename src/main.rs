mod config;
mod overlay;
mod scroll;
mod x11;

use anyhow::{Context, Result};
use clap::Parser;
use config::Config;
use overlay::OverlayWindow;
use scroll::ScrollEngine;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tracing_subscriber::EnvFilter;
use x11::events::{ButtonAction, EventCapture};
use x11::xtest::ScrollInjector;
use x11rb::connection::Connection;
use x11rb::protocol::Event;

/// Global flag for graceful shutdown
static RUNNING: AtomicBool = AtomicBool::new(true);

fn main() -> Result<()> {
    // Parse command-line arguments
    let config = Config::parse();

    // Setup logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("autoscrollx=info")),
        )
        .init();

    tracing::info!("AutoScrollX v{}", env!("CARGO_PKG_VERSION"));
    tracing::debug!("Configuration: {:?}", config);

    // Validate configuration
    config
        .validate()
        .context("Invalid configuration")?;

    // Setup signal handlers for graceful shutdown
    setup_signal_handlers()?;

    // Check for X11 environment
    if std::env::var("WAYLAND_DISPLAY").is_ok() {
        tracing::warn!("WAYLAND_DISPLAY is set. This tool only works on X11, not Wayland.");
        tracing::warn!("Please run under X11 or XWayland.");
    }

    // Connect to X11
    let (conn, screen_num) = x11::setup_connection()?;

    // Initialize subsystems
    tracing::info!("Initializing XInput2 event capture...");
    let event_capture = EventCapture::new(conn.clone(), screen_num)
        .context("Failed to initialize XInput2 event capture")?;

    tracing::info!("Initializing XTest scroll injector...");
    let scroll_injector = ScrollInjector::new(conn.clone())
        .context("Failed to initialize XTest scroll injector")?;

    let overlay = if !config.no_overlay {
        tracing::info!("Creating overlay window...");
        match OverlayWindow::new(conn.clone(), screen_num) {
            Ok(overlay) => Some(overlay),
            Err(e) => {
                tracing::error!("Failed to create overlay window: {}. Running without overlay.", e);
                tracing::info!("You can disable this warning with --no-overlay");
                None
            }
        }
    } else {
        tracing::info!("Overlay disabled by --no-overlay flag");
        None
    };

    let mut scroll_engine = ScrollEngine::new(config.clone());

    tracing::info!("AutoScrollX initialized. Press middle mouse button to toggle autoscroll.");
    tracing::info!("Press Ctrl+C to exit.");

    if config.dry_run {
        tracing::warn!("DRY RUN MODE: Will log scroll events but not inject them");
    }

    // Run the main event loop
    run_event_loop(
        conn,
        event_capture,
        scroll_injector,
        overlay,
        &mut scroll_engine,
        &config,
    )?;

    tracing::info!("AutoScrollX exiting gracefully");

    Ok(())
}

/// Setup signal handlers for graceful shutdown
fn setup_signal_handlers() -> Result<()> {
    let running = Arc::new(RUNNING);

    // Handle SIGINT (Ctrl+C) and SIGTERM
    signal_hook::flag::register(signal_hook::consts::SIGINT, running.clone())
        .context("Failed to register SIGINT handler")?;
    signal_hook::flag::register(signal_hook::consts::SIGTERM, running.clone())
        .context("Failed to register SIGTERM handler")?;

    Ok(())
}

/// Main event loop
fn run_event_loop(
    conn: Arc<x11rb::rust_connection::RustConnection>,
    event_capture: EventCapture,
    scroll_injector: ScrollInjector,
    overlay: Option<OverlayWindow>,
    scroll_engine: &mut ScrollEngine,
    config: &Config,
) -> Result<()> {
    let tick_duration = config.tick_interval();
    let mut middle_button_pressed = false;

    // Track current mouse position
    let mut mouse_pos = event_capture.query_pointer().unwrap_or((0, 0));

    while RUNNING.load(Ordering::SeqCst) {
        // Different behavior based on whether we're actively scrolling
        if !scroll_engine.is_active() {
            // Idle state: block waiting for events (zero CPU usage)
            match conn.wait_for_event() {
                Ok(event) => {
                    handle_event(
                        event,
                        &event_capture,
                        scroll_engine,
                        &overlay,
                        &mut mouse_pos,
                        &mut middle_button_pressed,
                    )?;
                }
                Err(e) => {
                    tracing::error!("Error waiting for event: {}", e);
                    break;
                }
            }
        } else {
            // Active state: poll for events and run tick loop
            // Process all pending events without blocking
            while let Some(event) = conn.poll_for_event().context("Failed to poll for event")? {
                handle_event(
                    event,
                    &event_capture,
                    scroll_engine,
                    &overlay,
                    &mut mouse_pos,
                    &mut middle_button_pressed,
                )?;

                // Check if autoscroll was stopped during event handling
                if !scroll_engine.is_active() {
                    break;
                }
            }

            // If still active after processing events, perform scroll tick
            if scroll_engine.is_active() {
                let events = scroll_engine.tick(mouse_pos.0, mouse_pos.1);

                if !events.is_empty() {
                    if config.dry_run {
                        tracing::info!("DRY RUN: Would inject {} scroll events", events.len());
                    } else {
                        scroll_injector
                            .inject_scrolls(&events)
                            .context("Failed to inject scroll events")?;
                    }
                }

                // Sleep to maintain tick rate
                std::thread::sleep(tick_duration);
            }
        }
    }

    // Clean up: ensure overlay is hidden on exit
    if let Some(overlay) = &overlay {
        let _ = overlay.hide();
    }

    Ok(())
}

/// Handle a single X11 event
fn handle_event(
    event: Event,
    event_capture: &EventCapture,
    scroll_engine: &mut ScrollEngine,
    overlay: &Option<OverlayWindow>,
    mouse_pos: &mut (i32, i32),
    middle_button_pressed: &mut bool,
) -> Result<()> {
    // Handle middle button events
    if let Some(action) = event_capture.is_middle_button(&event) {
        match action {
            ButtonAction::Press { .. } => {
                if !*middle_button_pressed {
                    // Query current pointer position for anchor
                    *mouse_pos = event_capture.query_pointer()?;

                    // Toggle autoscroll state
                    if scroll_engine.is_active() {
                        // Stop autoscroll
                        scroll_engine.stop();
                        if let Some(overlay) = overlay {
                            overlay.hide()?;
                        }
                        tracing::info!("Autoscroll stopped");
                    } else {
                        // Start autoscroll
                        scroll_engine.start(mouse_pos.0, mouse_pos.1);
                        if let Some(overlay) = overlay {
                            overlay.show_at(mouse_pos.0, mouse_pos.1)?;
                        }
                        tracing::info!("Autoscroll started at {:?}", mouse_pos);
                    }

                    *middle_button_pressed = true;
                }
            }
            ButtonAction::Release { .. } => {
                *middle_button_pressed = false;
            }
        }
    }

    // Update mouse position on any event (we query it when needed)
    // This avoids needing to parse raw motion events in detail
    if scroll_engine.is_active() {
        // Only query pointer during active scrolling to reduce overhead
        if let Ok(pos) = event_capture.query_pointer() {
            *mouse_pos = pos;
        }
    }

    Ok(())
}
