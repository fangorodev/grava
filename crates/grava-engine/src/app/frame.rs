use std::time::Duration;

#[cfg(target_arch = "wasm32")]
pub(crate) type Instant = web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type Instant = std::time::Instant;

use super::config::EngineConfig;
use crate::game::{FrameInfo, TickInfo};

pub(crate) fn now() -> Instant {
    Instant::now()
}

/// Fixed-timestep accumulator driven by injected timestamps.
pub(crate) struct FixedTimestep {
    fixed_delta: Duration,
    max_frame_delta: Duration,
    max_ticks_per_frame: u32,
    accumulator: Duration,
    last_timestamp: Option<Instant>,
    tick_index: u64,
    simulation_elapsed: Duration,
    render_frame: u64,
}

impl FixedTimestep {
    pub(crate) fn from_config(config: &EngineConfig) -> Self {
        Self {
            fixed_delta: config.fixed_delta(),
            max_frame_delta: config.max_frame_delta,
            max_ticks_per_frame: config.max_ticks_per_frame,
            accumulator: Duration::ZERO,
            last_timestamp: None,
            tick_index: 0,
            simulation_elapsed: Duration::ZERO,
            render_frame: 0,
        }
    }

    /// Advances the accumulator to `timestamp`, invoking `on_tick` for each
    /// executed fixed tick, and returns render information for the frame.
    pub(crate) fn advance(
        &mut self,
        timestamp: Instant,
        mut on_tick: impl FnMut(&TickInfo),
    ) -> FrameInfo {
        self.render_frame = self.render_frame.saturating_add(1);

        let Some(last_timestamp) = self.last_timestamp else {
            // The first frame establishes the clock baseline without a synthetic tick.
            self.last_timestamp = Some(timestamp);
            return self.frame_info(0.0);
        };
        self.last_timestamp = Some(timestamp);

        let elapsed = timestamp
            .saturating_duration_since(last_timestamp)
            .min(self.max_frame_delta);
        self.accumulator = self.accumulator.saturating_add(elapsed);

        let mut ticks_executed = 0;
        while ticks_executed < self.max_ticks_per_frame && self.accumulator >= self.fixed_delta {
            self.accumulator = self.accumulator.saturating_sub(self.fixed_delta);
            self.tick_index = self.tick_index.saturating_add(1);
            self.simulation_elapsed = self.simulation_elapsed.saturating_add(self.fixed_delta);
            let tick = TickInfo {
                delta: self.fixed_delta,
                index: self.tick_index,
                elapsed: self.simulation_elapsed,
            };
            on_tick(&tick);
            ticks_executed += 1;
        }

        if ticks_executed == self.max_ticks_per_frame && self.accumulator >= self.fixed_delta {
            // The catch-up cap was reached. Drop whole excess ticks while keeping
            // the sub-tick remainder for interpolation.
            self.discard_excess_ticks();
        }

        let alpha = self.alpha();
        self.frame_info(alpha)
    }

    /// Resets the wall-clock baseline and partial-tick accumulator.
    ///
    /// Simulation tick counters and elapsed simulation time are preserved.
    pub(crate) fn reset_clock(&mut self) {
        self.accumulator = Duration::ZERO;
        self.last_timestamp = None;
    }

    fn discard_excess_ticks(&mut self) {
        let fixed_nanos = self.fixed_delta.as_nanos();
        if fixed_nanos == 0 {
            self.accumulator = Duration::ZERO;
            return;
        }
        let remainder = self.accumulator.as_nanos() % fixed_nanos;
        let remainder_nanos = u64::try_from(remainder).unwrap_or(u64::MAX);
        self.accumulator = Duration::from_nanos(remainder_nanos);
    }

    fn alpha(&self) -> f32 {
        let fixed_nanos = self.fixed_delta.as_nanos();
        if fixed_nanos == 0 {
            return 0.0;
        }
        let ratio = (self.accumulator.as_nanos() as f64 / fixed_nanos as f64) as f32;
        ratio.clamp(0.0, 1.0 - f32::EPSILON)
    }

    fn frame_info(&self, alpha: f32) -> FrameInfo {
        FrameInfo {
            alpha,
            tick_index: self.tick_index,
            simulation_elapsed: self.simulation_elapsed,
            render_frame: self.render_frame,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{FixedTimestep, Instant};
    use crate::app::EngineConfig;
    use crate::game::TickInfo;

    fn config(
        simulation_hz: u32,
        max_frame_delta: Duration,
        max_ticks_per_frame: u32,
    ) -> EngineConfig {
        EngineConfig {
            simulation_hz,
            max_frame_delta,
            max_ticks_per_frame,
            ..EngineConfig::default()
        }
    }

    fn fixed_100hz(max_ticks_per_frame: u32) -> EngineConfig {
        config(100, Duration::from_millis(100), max_ticks_per_frame)
    }

    #[test]
    fn first_advance_produces_no_tick_and_zero_alpha() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        let mut ticks = Vec::new();

        let frame = clock.advance(base, |tick| ticks.push(*tick));

        assert!(ticks.is_empty());
        assert_eq!(frame.alpha, 0.0);
        assert_eq!(frame.tick_index, 0);
        assert_eq!(frame.simulation_elapsed, Duration::ZERO);
        assert_eq!(frame.render_frame, 1);
    }

    #[test]
    fn frame_shorter_than_one_tick_produces_no_ticks_and_fractional_alpha() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        let mut ticks = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));

        let frame = clock.advance(base + Duration::from_millis(4), |tick| ticks.push(*tick));

        assert!(ticks.is_empty());
        assert_eq!(frame.tick_index, 0);
        assert_eq!(frame.simulation_elapsed, Duration::ZERO);
        assert_eq!(frame.render_frame, 2);
        assert!((frame.alpha - 0.4).abs() < 1e-6);
        assert!((0.0..1.0).contains(&frame.alpha));
    }

    #[test]
    fn multiple_ticks_run_with_remainder_alpha() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        let mut ticks: Vec<TickInfo> = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));

        let frame = clock.advance(base + Duration::from_millis(25), |tick| ticks.push(*tick));

        assert_eq!(ticks.len(), 2);
        assert_eq!(ticks[0].index, 1);
        assert_eq!(ticks[0].delta, Duration::from_millis(10));
        assert_eq!(ticks[0].elapsed, Duration::from_millis(10));
        assert_eq!(ticks[1].index, 2);
        assert_eq!(ticks[1].delta, Duration::from_millis(10));
        assert_eq!(ticks[1].elapsed, Duration::from_millis(20));
        assert_eq!(frame.tick_index, 2);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(20));
        assert!((frame.alpha - 0.5).abs() < 1e-6);
    }

    #[test]
    fn max_frame_delta_clamps_large_elapsed_time() {
        let config = config(100, Duration::from_millis(50), 10);
        let mut clock = FixedTimestep::from_config(&config);
        let base = Instant::now();
        let mut ticks = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));

        let frame = clock.advance(base + Duration::from_secs(1), |tick| ticks.push(*tick));

        assert_eq!(ticks.len(), 5);
        assert_eq!(frame.tick_index, 5);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(50));
        assert_eq!(frame.alpha, 0.0);
    }

    #[test]
    fn max_ticks_per_frame_caps_and_discards_excess_time() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(3));
        let base = Instant::now();
        let mut ticks = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));

        // 55 ms contains 5.5 ticks; only 3 execute and 2 whole ticks are discarded,
        // leaving a 5 ms sub-tick remainder.
        let frame = clock.advance(base + Duration::from_millis(55), |tick| ticks.push(*tick));
        assert_eq!(ticks.len(), 3);
        assert_eq!(frame.tick_index, 3);
        assert!((frame.alpha - 0.5).abs() < 1e-6);

        // A zero-elapsed frame does not run the discarded ticks.
        ticks.clear();
        let frame = clock.advance(base + Duration::from_millis(55), |tick| ticks.push(*tick));
        assert!(ticks.is_empty());
        assert_eq!(frame.tick_index, 3);
        assert!((frame.alpha - 0.5).abs() < 1e-6);

        // The retained remainder still combines with new time for the next tick.
        let frame = clock.advance(base + Duration::from_millis(60), |tick| ticks.push(*tick));
        assert_eq!(ticks.len(), 1);
        assert_eq!(ticks[0].index, 4);
        assert_eq!(frame.tick_index, 4);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(40));
        assert_eq!(frame.alpha, 0.0);
    }

    #[test]
    fn simulation_elapsed_accumulates_only_from_executed_ticks() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        let mut ticks = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));

        let frame = clock.advance(base + Duration::from_millis(25), |tick| ticks.push(*tick));
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(20));

        let frame = clock.advance(base + Duration::from_millis(29), |tick| ticks.push(*tick));
        assert_eq!(frame.tick_index, 2);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(20));

        let frame = clock.advance(base + Duration::from_millis(35), |tick| ticks.push(*tick));
        assert_eq!(frame.tick_index, 3);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(30));
        assert_eq!(
            ticks.last().map(|tick| tick.elapsed),
            Some(Duration::from_millis(30))
        );
    }

    #[test]
    fn reset_clock_discards_accumulator_and_paused_time() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        let mut ticks = Vec::new();
        clock.advance(base, |tick| ticks.push(*tick));
        clock.advance(base + Duration::from_millis(25), |tick| ticks.push(*tick));
        assert_eq!(ticks.len(), 2);

        clock.reset_clock();

        // The first advance after resume establishes a new baseline and does not
        // simulate the paused span.
        let frame = clock.advance(base + Duration::from_secs(1), |tick| ticks.push(*tick));
        assert_eq!(ticks.len(), 2);
        assert_eq!(frame.alpha, 0.0);
        assert_eq!(frame.tick_index, 2);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(20));

        // The old 5 ms remainder was discarded with the accumulator.
        let frame = clock.advance(
            base + Duration::from_secs(1) + Duration::from_millis(5),
            |tick| ticks.push(*tick),
        );
        assert_eq!(ticks.len(), 2);
        assert!((frame.alpha - 0.5).abs() < 1e-6);

        let frame = clock.advance(
            base + Duration::from_secs(1) + Duration::from_millis(10),
            |tick| ticks.push(*tick),
        );
        assert_eq!(ticks.len(), 3);
        assert_eq!(ticks[2].index, 3);
        assert_eq!(frame.tick_index, 3);
        assert_eq!(frame.simulation_elapsed, Duration::from_millis(30));
    }

    #[test]
    fn alpha_stays_below_one_near_tick_boundary() {
        let mut clock = FixedTimestep::from_config(&fixed_100hz(5));
        let base = Instant::now();
        clock.advance(base, |_| {});

        let frame = clock.advance(base + Duration::from_nanos(9_999_999), |_| {});
        assert!(frame.alpha >= 0.0 && frame.alpha < 1.0);
    }
}
