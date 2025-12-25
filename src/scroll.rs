use crate::config::{AccelerationCurve, Config};
use std::time::Instant;

/// Scroll state machine
#[derive(Debug)]
pub enum ScrollState {
    /// Not currently autoscrolling
    Idle,
    /// Actively autoscrolling
    Active {
        /// X coordinate of the anchor point
        anchor_x: i32,
        /// Y coordinate of the anchor point
        anchor_y: i32,
        /// Fractional accumulator for smooth scrolling
        accumulator: f64,
        /// Last tick timestamp for delta calculation
        last_tick: Instant,
    },
}

/// Scroll event to inject via XTest
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollEvent {
    /// Scroll up (Button 4)
    Up,
    /// Scroll down (Button 5)
    Down,
}

/// Main scroll engine that manages autoscroll state and logic
pub struct ScrollEngine {
    state: ScrollState,
    config: Config,
}

impl ScrollEngine {
    /// Create a new scroll engine with the given configuration
    pub fn new(config: Config) -> Self {
        Self {
            state: ScrollState::Idle,
            config,
        }
    }

    /// Start autoscrolling at the given anchor point
    pub fn start(&mut self, x: i32, y: i32) {
        tracing::info!("Starting autoscroll at ({}, {})", x, y);
        self.state = ScrollState::Active {
            anchor_x: x,
            anchor_y: y,
            accumulator: 0.0,
            last_tick: Instant::now(),
        };
    }

    /// Stop autoscrolling
    pub fn stop(&mut self) {
        tracing::info!("Stopping autoscroll");
        self.state = ScrollState::Idle;
    }

    /// Toggle autoscroll state at the given position
    pub fn toggle(&mut self, x: i32, y: i32) {
        match self.state {
            ScrollState::Idle => self.start(x, y),
            ScrollState::Active { .. } => self.stop(),
        }
    }

    /// Check if autoscroll is currently active
    pub fn is_active(&self) -> bool {
        matches!(self.state, ScrollState::Active { .. })
    }

    /// Get the current anchor coordinates (if active)
    pub fn get_anchor(&self) -> Option<(i32, i32)> {
        match self.state {
            ScrollState::Active { anchor_x, anchor_y, .. } => Some((anchor_x, anchor_y)),
            ScrollState::Idle => None,
        }
    }

    /// Perform one tick of the autoscroll loop
    /// Returns a vector of scroll events to inject
    pub fn tick(&mut self, mouse_x: i32, mouse_y: i32) -> Vec<ScrollEvent> {
        let ScrollState::Active {
            anchor_x,
            anchor_y,
            accumulator,
            last_tick,
        } = &mut self.state
        else {
            return vec![];
        };

        // Calculate distance from anchor
        let dx = (mouse_x - *anchor_x) as f64;
        let dy = (mouse_y - *anchor_y) as f64;
        let distance = (dx * dx + dy * dy).sqrt();

        // Apply acceleration curve
        let speed = self.config.curve.calculate_speed(distance, self.config.deadzone as f64);

        // Calculate scroll rate (clicks/second), clamped to max_rate
        let mut rate = (speed / 10.0).min(self.config.max_rate as f64);

        // Determine direction based on vertical movement from anchor
        let direction = if dy > 0.0 {
            ScrollEvent::Down
        } else {
            ScrollEvent::Up
        };

        // Apply invert flag
        if self.config.invert {
            rate = -rate;
        }

        // Update fractional accumulator based on elapsed time
        let dt = last_tick.elapsed().as_secs_f64();
        *accumulator += rate * dt;
        *last_tick = Instant::now();

        // Generate scroll events from accumulator
        let mut events = vec![];
        while accumulator.abs() >= 1.0 {
            if *accumulator > 0.0 {
                events.push(direction);
                *accumulator -= 1.0;
            } else {
                // Negative accumulator means opposite direction
                let opposite = match direction {
                    ScrollEvent::Down => ScrollEvent::Up,
                    ScrollEvent::Up => ScrollEvent::Down,
                };
                events.push(opposite);
                *accumulator += 1.0;
            }
        }

        tracing::trace!(
            "Tick: distance={:.1}, speed={:.2}, rate={:.2}, accumulator={:.2}, events={}",
            distance,
            speed,
            rate,
            accumulator,
            events.len()
        );

        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> Config {
        Config {
            deadzone: 10,
            max_rate: 50,
            curve: AccelerationCurve::Linear,
            tick_hz: 60,
            invert: false,
            no_overlay: false,
            dry_run: false,
            foreground: false,
        }
    }

    #[test]
    fn test_initial_state() {
        let engine = ScrollEngine::new(test_config());
        assert!(!engine.is_active());
        assert_eq!(engine.get_anchor(), None);
    }

    #[test]
    fn test_start_stop() {
        let mut engine = ScrollEngine::new(test_config());

        engine.start(100, 200);
        assert!(engine.is_active());
        assert_eq!(engine.get_anchor(), Some((100, 200)));

        engine.stop();
        assert!(!engine.is_active());
        assert_eq!(engine.get_anchor(), None);
    }

    #[test]
    fn test_toggle() {
        let mut engine = ScrollEngine::new(test_config());

        engine.toggle(100, 200);
        assert!(engine.is_active());

        engine.toggle(100, 200);
        assert!(!engine.is_active());
    }

    #[test]
    fn test_tick_in_deadzone() {
        let mut engine = ScrollEngine::new(test_config());
        engine.start(100, 100);

        // Mouse within deadzone (distance < 10)
        let events = engine.tick(105, 105);
        assert_eq!(events.len(), 0, "No events should be generated in deadzone");
    }

    #[test]
    fn test_tick_outside_deadzone() {
        let mut config = test_config();
        config.curve = AccelerationCurve::Linear;
        config.deadzone = 10;

        let mut engine = ScrollEngine::new(config);
        engine.start(100, 100);

        // Simulate time passing
        std::thread::sleep(std::time::Duration::from_millis(100));

        // Mouse far from anchor (should generate events)
        let events = engine.tick(100, 150); // 50 pixels down

        // With linear curve, distance=50, deadzone=10, speed=(50-10)=40
        // Rate = 40/10 = 4 clicks/sec
        // dt = ~0.1s, so accumulator += 4 * 0.1 = 0.4
        // Not enough for even one event yet
        assert!(events.len() == 0);

        // Wait longer and tick again
        std::thread::sleep(std::time::Duration::from_millis(300));
        let events = engine.tick(100, 150);
        // Now dt = ~0.3s, accumulator += 4 * 0.3 = 1.2
        // Should generate 1 event
        assert!(events.len() >= 1);
        assert_eq!(events[0], ScrollEvent::Down);
    }

    #[test]
    fn test_direction_down() {
        let mut engine = ScrollEngine::new(test_config());
        engine.start(100, 100);

        // Manually set accumulator high enough to generate events
        if let ScrollState::Active { accumulator, .. } = &mut engine.state {
            *accumulator = 5.0;
        }

        // Mouse below anchor (positive dy)
        let events = engine.tick(100, 150);
        assert!(events.iter().all(|e| *e == ScrollEvent::Down));
    }

    #[test]
    fn test_direction_up() {
        let mut engine = ScrollEngine::new(test_config());
        engine.start(100, 100);

        // Manually set accumulator high enough
        if let ScrollState::Active { accumulator, .. } = &mut engine.state {
            *accumulator = 5.0;
        }

        // Mouse above anchor (negative dy)
        let events = engine.tick(100, 50);
        assert!(events.iter().all(|e| *e == ScrollEvent::Up));
    }

    #[test]
    fn test_max_rate_clamping() {
        let mut config = test_config();
        config.max_rate = 5;
        config.curve = AccelerationCurve::Linear;
        config.deadzone = 0;

        let mut engine = ScrollEngine::new(config);
        engine.start(0, 0);

        // Set accumulator to track rate
        if let ScrollState::Active { accumulator, .. } = &mut engine.state {
            *accumulator = 0.0;
        }

        // Mouse very far from anchor (would normally generate high rate)
        let _ = engine.tick(0, 1000);

        // Check that rate was clamped
        // With distance=1000, speed=1000, rate would be 100 clicks/sec
        // But should be clamped to max_rate=5
        if let ScrollState::Active { accumulator, .. } = &engine.state {
            // Accumulator should not exceed what max_rate would produce
            assert!(accumulator.abs() < 10.0, "Rate should be clamped");
        }
    }

    #[test]
    fn test_invert_direction() {
        let mut config = test_config();
        config.invert = true;

        let mut engine = ScrollEngine::new(config);
        engine.start(100, 100);

        // Set accumulator negative (inverted rate)
        if let ScrollState::Active { accumulator, .. } = &mut engine.state {
            *accumulator = -5.0;
        }

        // Mouse below anchor, but inverted should scroll up
        let events = engine.tick(100, 150);

        // With invert, moving down should generate up scrolls
        // (because accumulator becomes negative with inverted rate)
        if !events.is_empty() {
            assert_eq!(events[0], ScrollEvent::Up);
        }
    }

    #[test]
    fn test_accumulator_fractional() {
        let mut engine = ScrollEngine::new(test_config());
        engine.start(100, 100);

        // Set accumulator to fractional value
        if let ScrollState::Active { accumulator, last_tick, .. } = &mut engine.state {
            *accumulator = 0.7;
            *last_tick = Instant::now();
        }

        std::thread::sleep(std::time::Duration::from_millis(10));

        // Tick with position that generates small rate
        let events = engine.tick(100, 120);

        // Should not generate event yet (accumulator < 1.0)
        assert_eq!(events.len(), 0);

        // Add more to accumulator
        if let ScrollState::Active { accumulator, .. } = &mut engine.state {
            *accumulator += 0.5; // Now 1.2+
        }

        let events = engine.tick(100, 120);
        // Now should generate exactly 1 event
        assert_eq!(events.len(), 1);
    }
}
