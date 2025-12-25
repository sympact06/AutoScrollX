# AutoScrollX

[![CI](https://github.com/sympact06/autoscrollx/workflows/CI/badge.svg)](https://github.com/sympact06/autoscrollx/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

X11 autoscroll tool with Windows-like middle-click behavior for Linux.

## Features

- **Global Middle-Click Autoscroll**: Works across all applications on X11
- **Smooth Scrolling**: Configurable acceleration curves (linear, quadratic, cubic)
- **Visual Anchor Indicator**: Transparent overlay shows scroll anchor point
- **Low CPU Usage**: Sleeps when idle, efficient event-driven design
- **Highly Configurable**: Adjust deadzone, speed, tick rate, and curve
- **System Integration**: Systemd service and XDG autostart support

## Demo

Middle-click anywhere to toggle autoscroll mode. Move the mouse up/down to scroll, with speed increasing as you move farther from the anchor point. Middle-click again to stop.

## Requirements

- **X11 Display Server** (does not work on Wayland)
- XInput2 extension (version 2.1 or higher)
- XTest extension (version 2.0 or higher)

**Build Dependencies (Ubuntu/Debian):**
```bash
sudo apt-get install libx11-dev libcairo2-dev pkg-config build-essential
```

## Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/sympact06/autoscrollx.git
cd autoscrollx

# Build release binary
cargo build --release

# Install to /usr/local/bin (optional)
sudo cp target/release/autoscrollx /usr/local/bin/
```

## Usage

### Basic Usage

```bash
# Run with default settings
autoscrollx

# Run in foreground (don't daemonize)
autoscrollx --foreground

# Disable overlay indicator
autoscrollx --no-overlay

# Dry-run mode (log events but don't inject scrolls)
autoscrollx --dry-run
```

### Configuration Options

```bash
autoscrollx --help
```

**Available Options:**
- `--deadzone <PX>` - Deadzone radius in pixels (default: 8)
- `--max-rate <CLICKS_PER_SEC>` - Maximum scroll rate (default: 50)
- `--curve <linear|quadratic|cubic>` - Acceleration curve (default: quadratic)
- `--tick-hz <HZ>` - Tick rate in Hz (default: 120)
- `--invert` - Invert scroll direction
- `--no-overlay` - Disable overlay indicator
- `--dry-run` - Log events but don't inject scrolls
- `--foreground` - Run in foreground

### Tuning Examples

```bash
# Slower, more controlled scrolling
autoscrollx --max-rate 30 --curve linear

# Faster, more aggressive scrolling
autoscrollx --max-rate 80 --curve cubic

# Larger deadzone for less sensitive scrolling
autoscrollx --deadzone 20

# Lower tick rate for reduced CPU usage
autoscrollx --tick-hz 60
```

### Logging

Set the `RUST_LOG` environment variable to control logging level:

```bash
# Info level (default)
RUST_LOG=autoscrollx=info autoscrollx

# Debug level
RUST_LOG=autoscrollx=debug autoscrollx

# Trace level (very verbose)
RUST_LOG=autoscrollx=trace autoscrollx
```

## System Integration

### Systemd User Service

Run AutoScrollX automatically on login:

```bash
# Copy service file
mkdir -p ~/.config/systemd/user/
cp packaging/systemd/autoscrollx.service ~/.config/systemd/user/

# Edit the ExecStart path if needed
nano ~/.config/systemd/user/autoscrollx.service

# Enable and start the service
systemctl --user enable --now autoscrollx

# Check status
systemctl --user status autoscrollx

# View logs
journalctl --user -u autoscrollx -f
```

### XDG Autostart

Alternative method using XDG autostart:

```bash
# Copy desktop file
mkdir -p ~/.config/autostart/
cp packaging/autostart/autoscrollx.desktop ~/.config/autostart/

# Edit the Exec path if needed
nano ~/.config/autostart/autoscrollx.desktop
```

## Troubleshooting

### "Failed to connect to X11 server"

**Check if running X11 (not Wayland):**
```bash
echo $XDG_SESSION_TYPE
```
Should output `x11`. If it says `wayland`, you need to switch to an X11 session.

**On GNOME:**
- Log out
- Click the gear icon at login screen
- Select "GNOME on Xorg" or "Ubuntu on Xorg"

**Set DISPLAY variable:**
```bash
export DISPLAY=:0
autoscrollx
```

### "XInput2 version 2.1 or higher required"

Check XInput version:
```bash
xinput --version
```

Ensure your X server is up to date.

### "XTest extension not available"

Check if XTest is enabled:
```bash
xdpyinfo | grep -i xtest
```

XTest is typically enabled by default on most X11 installations.

### Overlay has black background (not transparent)

**Check if compositing manager is running:**
```bash
xprop -root _NET_WM_CM_S0
```

If no output, you need a compositing manager:
- **GNOME/Unity**: Compositing built-in
- **KDE**: Compositing in System Settings → Display
- **XFCE**: Settings → Window Manager Tweaks → Compositor
- **i3/bspwm**: Use `compton` or `picom`

**Workaround:** Run with `--no-overlay` flag.

### Middle-click pastes text instead of scrolling

This is GNOME's "primary paste" feature. Disable it:
```bash
gsettings set org.gnome.desktop.interface gtk-enable-primary-paste false
```

### High CPU usage

**Reduce tick rate:**
```bash
autoscrollx --tick-hz 60
```

**Check for runaway scrolling:** Ensure you're stopping autoscroll by clicking middle button again.

### Scrolling too fast/slow

**Adjust max rate:**
```bash
autoscrollx --max-rate 30  # Slower
autoscrollx --max-rate 80  # Faster
```

**Change curve:**
```bash
autoscrollx --curve linear     # Most gradual
autoscrollx --curve quadratic  # Balanced (default)
autoscrollx --curve cubic      # Most aggressive
```

**Adjust deadzone:**
```bash
autoscrollx --deadzone 15  # Larger deadzone = less sensitive
```

## X11 vs Wayland

AutoScrollX only works on X11 because it relies on:
- **XInput2** for global input capture
- **XTest** for injecting scroll events

Wayland's security model prohibits global input capture and event injection. This is intentional for security reasons. To use AutoScrollX:
- Run an X11 session (most distros offer "GNOME on Xorg" or similar)
- Or use XWayland (compatibility varies)

## Development

### Building

```bash
cargo build
```

### Testing

```bash
# Run unit tests (no X11 required)
cargo test

# Run all tests including ignored ones (requires X11)
cargo test -- --ignored

# Run lints
cargo fmt -- --check
cargo clippy -- -D warnings
```

### Project Structure

```
src/
├── main.rs       # Entry point, event loop, signal handling
├── config.rs     # CLI configuration
├── scroll.rs     # State machine, acceleration curves
├── x11/
│   ├── mod.rs    # X11 connection setup
│   ├── events.rs # XInput2 event capture
│   └── xtest.rs  # Scroll injection
└── overlay.rs    # Anchor indicator window
```

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Credits

See [CREDITS.md](CREDITS.md) for acknowledgments and attribution.

## Security

To report security vulnerabilities, please see [SECURITY.md](SECURITY.md).
