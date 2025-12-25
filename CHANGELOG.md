# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2025-12-25

### Added
- Initial release of AutoScrollX
- Global middle-click autoscroll functionality using XInput2
- Smooth scrolling with configurable acceleration curves (linear, quadratic, cubic)
- Visual anchor indicator with transparent overlay
- XTest-based scroll event injection
- Configurable deadzone, max rate, and tick rate
- Command-line interface with clap
- Systemd user service integration
- XDG autostart desktop entry
- Comprehensive documentation (README, CONTRIBUTING, etc.)
- Unit tests for core logic (curves, state machine)
- GitHub Actions CI/CD pipeline
- Signal handling for graceful shutdown (SIGINT, SIGTERM)
- Dry-run mode for testing
- Overlay disable option
- Direction inversion support
- Structured logging with tracing

### Technical Details
- Built with Rust 2021 edition
- Uses x11rb for X11 protocol interaction
- Cairo for overlay rendering
- Low CPU usage: blocks when idle, sleeps in tick loop
- Production-quality error handling with anyhow

[Unreleased]: https://github.com/sympact06/autoscrollx/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/sympact06/autoscrollx/releases/tag/v0.1.0
