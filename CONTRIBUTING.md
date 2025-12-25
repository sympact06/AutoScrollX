# Contributing to AutoScrollX

Thank you for your interest in contributing to AutoScrollX! This document provides guidelines and instructions for contributing.

## Getting Started

### Prerequisites

- Rust toolchain (stable)
- X11 development libraries
- Git

**Install dependencies (Ubuntu/Debian):**
```bash
sudo apt-get install libx11-dev libcairo2-dev pkg-config build-essential
```

**Install Rust:**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Setting Up Development Environment

```bash
# Fork the repository on GitHub, then clone your fork
git clone https://github.com/YOUR_USERNAME/autoscrollx.git
cd autoscrollx

# Add upstream remote
git remote add upstream https://github.com/sympact06/autoscrollx.git

# Create a new branch for your work
git checkout -b feature/your-feature-name
```

## Development Workflow

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

### Testing

```bash
# Run unit tests (no X11 required)
cargo test

# Run all tests including ignored ones (requires X11 session)
cargo test -- --ignored

# Run tests with output
cargo test -- --nocapture
```

### Code Quality

Before submitting a pull request, ensure your code passes all checks:

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run clippy lints
cargo clippy -- -D warnings

# Check for common mistakes
cargo clippy --all-targets --all-features -- -D warnings
```

### Running Locally

```bash
# Run with debug logging
RUST_LOG=autoscrollx=debug cargo run

# Run with specific configuration
cargo run -- --deadzone 10 --max-rate 40 --curve quadratic

# Dry-run mode (doesn't inject scroll events)
cargo run -- --dry-run --foreground
```

## Contribution Guidelines

### Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Pass all clippy lints without warnings
- Use meaningful variable and function names
- Add comments for complex logic
- Keep functions focused and small

### Commit Messages

Follow the [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples:**
```
feat(scroll): add exponential acceleration curve

Add new exponential curve option for scroll acceleration.
This provides an alternative to the existing linear, quadratic,
and cubic curves.

Closes #123
```

```
fix(overlay): prevent crash when ARGB visual unavailable

Gracefully fallback to default visual when 32-bit ARGB
visual is not available on the system.

Fixes #45
```

### Pull Request Process

1. **Update your fork:**
   ```bash
   git fetch upstream
   git rebase upstream/master
   ```

2. **Create a pull request:**
   - Provide a clear description of the changes
   - Reference any related issues
   - Include screenshots for UI changes
   - Ensure CI checks pass

3. **Code review:**
   - Address reviewer feedback
   - Keep the PR focused on a single concern
   - Squash commits if requested

4. **Merge:**
   - Maintainers will merge once approved
   - Delete your branch after merge

### Testing Guidelines

- Write unit tests for new functionality
- Ensure existing tests still pass
- Test on actual X11 system when possible
- Document any X11-specific test requirements

**Test organization:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pure_logic() {
        // Tests that don't require X11
    }

    #[test]
    #[ignore]
    fn test_x11_integration() {
        // Tests that require X11 session
        // Run with: cargo test -- --ignored
    }
}
```

## Areas for Contribution

### Good First Issues

Look for issues labeled `good-first-issue` on GitHub. These are suitable for newcomers.

### Potential Improvements

- **Horizontal scrolling support**
- **Configuration file support** (TOML/YAML)
- **GUI configuration tool**
- **Per-application scroll profiles**
- **Additional acceleration curves**
- **Wayland support** (if feasible)
- **Performance optimizations**
- **Better error messages**
- **Additional tests**

## Reporting Bugs

### Before Reporting

- Check if the issue already exists
- Verify you're running the latest version
- Test with default configuration
- Check if it's an X11 vs Wayland issue

### Bug Report Template

```markdown
**Description:**
A clear description of the bug.

**Steps to Reproduce:**
1. Start autoscrollx with ...
2. Click middle button at ...
3. Move mouse to ...
4. Observe ...

**Expected Behavior:**
What should happen.

**Actual Behavior:**
What actually happens.

**Environment:**
- OS: Ubuntu 22.04
- Desktop Environment: GNOME 42
- Display Server: X11
- AutoScrollX Version: 0.1.0

**Logs:**
```
Paste relevant logs here (run with RUST_LOG=autoscrollx=debug)
```

**Additional Context:**
Any other relevant information.
```

## Feature Requests

Feature requests are welcome! Please:
- Explain the use case
- Describe the expected behavior
- Consider if it fits the project's scope
- Be open to discussion and alternatives

## Questions and Support

- **GitHub Discussions:** For questions and general discussion
- **GitHub Issues:** For bug reports and feature requests
- **README:** Check the troubleshooting section first

## Code of Conduct

This project follows the Contributor Covenant Code of Conduct. See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Recognition

Contributors are recognized in the [CREDITS.md](CREDITS.md) file and GitHub contributors page.

Thank you for contributing to AutoScrollX!
