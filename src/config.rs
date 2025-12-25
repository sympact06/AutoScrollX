use clap::Parser;
use std::time::Duration;

#[derive(Parser, Debug, Clone)]
#[command(name = "autoscrollx")]
#[command(version, about = "X11 autoscroll tool with Windows-like middle-click behavior", long_about = None)]
pub struct Config {
    /// Deadzone radius in pixels (no scrolling within this distance from anchor)
    #[arg(long, default_value = "8")]
    pub deadzone: u32,

    /// Maximum scroll rate in clicks per second
    #[arg(long, default_value = "50")]
    pub max_rate: u32,

    /// Acceleration curve: linear, quadratic, or cubic
    #[arg(long, default_value = "quadratic")]
    pub curve: AccelerationCurve,

    /// Tick rate in Hz (how often to update scrolling)
    #[arg(long, default_value = "120")]
    pub tick_hz: u32,

    /// Invert scroll direction
    #[arg(long)]
    pub invert: bool,

    /// Disable overlay indicator
    #[arg(long)]
    pub no_overlay: bool,

    /// Dry-run mode (log events but don't inject scrolls)
    #[arg(long)]
    pub dry_run: bool,

    /// Run in foreground (don't daemonize)
    #[arg(long)]
    pub foreground: bool,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum AccelerationCurve {
    /// Linear acceleration (speed proportional to distance)
    Linear,
    /// Quadratic acceleration (speed proportional to distance squared)
    Quadratic,
    /// Cubic acceleration (speed proportional to distance cubed)
    Cubic,
}

impl AccelerationCurve {
    /// Calculate speed multiplier based on distance from anchor
    /// Returns 0.0 if within deadzone, otherwise applies curve formula
    pub fn calculate_speed(&self, distance: f64, deadzone: f64) -> f64 {
        if distance <= deadzone {
            return 0.0;
        }

        let effective_distance = distance - deadzone;

        match self {
            AccelerationCurve::Linear => effective_distance,
            AccelerationCurve::Quadratic => effective_distance.powi(2) / 100.0,
            AccelerationCurve::Cubic => effective_distance.powi(3) / 10000.0,
        }
    }
}

impl Config {
    /// Get the tick interval as a Duration
    pub fn tick_interval(&self) -> Duration {
        Duration::from_micros((1_000_000 / self.tick_hz as u64).max(1))
    }

    /// Validate configuration values
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.tick_hz == 0 {
            anyhow::bail!("tick_hz must be greater than 0");
        }
        if self.tick_hz > 1000 {
            anyhow::bail!("tick_hz too high (max 1000 Hz)");
        }
        if self.max_rate > 200 {
            anyhow::bail!("max_rate too high (max 200 clicks/sec)");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linear_curve() {
        let curve = AccelerationCurve::Linear;
        assert_eq!(curve.calculate_speed(10.0, 5.0), 5.0);
        assert_eq!(curve.calculate_speed(20.0, 5.0), 15.0);
    }

    #[test]
    fn test_quadratic_curve() {
        let curve = AccelerationCurve::Quadratic;
        assert_eq!(curve.calculate_speed(10.0, 5.0), 0.25); // (10-5)²/100 = 25/100 = 0.25
        assert_eq!(curve.calculate_speed(15.0, 5.0), 1.0);  // (15-5)²/100 = 100/100 = 1.0
    }

    #[test]
    fn test_cubic_curve() {
        let curve = AccelerationCurve::Cubic;
        assert_eq!(curve.calculate_speed(10.0, 0.0), 0.1); // 10³/10000 = 0.1
    }

    #[test]
    fn test_deadzone() {
        let curve = AccelerationCurve::Linear;
        assert_eq!(curve.calculate_speed(5.0, 8.0), 0.0);  // Within deadzone
        assert_eq!(curve.calculate_speed(8.0, 8.0), 0.0);  // At deadzone boundary
        assert_eq!(curve.calculate_speed(9.0, 8.0), 1.0);  // Just outside deadzone
    }

    #[test]
    fn test_tick_interval() {
        let config = Config {
            deadzone: 8,
            max_rate: 50,
            curve: AccelerationCurve::Quadratic,
            tick_hz: 120,
            invert: false,
            no_overlay: false,
            dry_run: false,
            foreground: false,
        };

        let interval = config.tick_interval();
        // 120 Hz = 1000000/120 = 8333 microseconds
        assert_eq!(interval.as_micros(), 8333);
    }

    #[test]
    fn test_config_validation() {
        let mut config = Config {
            deadzone: 8,
            max_rate: 50,
            curve: AccelerationCurve::Quadratic,
            tick_hz: 120,
            invert: false,
            no_overlay: false,
            dry_run: false,
            foreground: false,
        };

        // Valid config
        assert!(config.validate().is_ok());

        // Invalid tick_hz = 0
        config.tick_hz = 0;
        assert!(config.validate().is_err());

        // Invalid tick_hz too high
        config.tick_hz = 2000;
        assert!(config.validate().is_err());

        // Reset to valid
        config.tick_hz = 120;

        // Invalid max_rate too high
        config.max_rate = 500;
        assert!(config.validate().is_err());
    }
}
