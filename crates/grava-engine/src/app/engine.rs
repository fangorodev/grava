use super::config::{EngineConfig, WindowConfig};
use super::frame::{FixedTimestep, Instant, now};
use super::winit_app;
use crate::error::EngineError;
use crate::game::{FrameInfo, GameState, WindowMetrics};

/// Steppable runtime core.
///
/// Clients can call [`Engine::run`] for a ready-made native/web host, while the
/// future editor can drive the runtime directly through [`Engine::advance`],
/// [`Engine::render`], [`Engine::resize`], [`Engine::suspend`],
/// [`Engine::resume`], and [`Engine::shutdown`].
pub struct Engine<G: GameState> {
    config: EngineConfig,
    timing: FixedTimestep,
    game: G,
    shutdown: bool,
}

impl<G: GameState> Engine<G> {
    /// Creates an engine with the default configuration.
    pub fn new(game: G) -> Self {
        Self::with_config(EngineConfig::default(), game)
    }

    /// Creates an engine with the supplied configuration.
    ///
    /// Construction is infallible. Invalid configuration is reported by
    /// [`EngineConfig::validate`] or by [`Engine::run`].
    pub fn with_config(config: EngineConfig, game: G) -> Self {
        let timing = FixedTimestep::from_config(&config);
        Self {
            config,
            timing,
            game,
            shutdown: false,
        }
    }

    /// Advances the simulation with the time elapsed since the previous call.
    ///
    /// Runs zero or more fixed ticks and returns interpolation information. The
    /// first call establishes the clock baseline and produces no ticks.
    pub fn advance(&mut self) -> FrameInfo {
        self.advance_at(now())
    }

    /// Renders the frame described by `frame`.
    pub fn render(&mut self, frame: &FrameInfo) {
        self.game.render(frame.alpha);
    }

    /// Forwards updated window metrics to the game.
    pub fn resize(&mut self, metrics: WindowMetrics) {
        self.game.on_resize(metrics);
    }

    /// Suspends the runtime and resets the frame clock.
    pub fn suspend(&mut self) {
        self.timing.reset_clock();
        self.game.on_suspend();
    }

    /// Resumes the runtime with a fresh clock baseline.
    pub fn resume(&mut self) {
        self.timing.reset_clock();
        self.game.on_resume();
    }

    /// Shuts the runtime down, invoking [`GameState::on_exit`] once.
    pub fn shutdown(&mut self) {
        if self.shutdown {
            return;
        }
        self.shutdown = true;
        self.game.on_exit();
    }

    /// Runs the engine with the built-in window host.
    ///
    /// On native targets this blocks until the window closes and returns any
    /// fatal startup or event-loop error. On WASM the event loop is spawned
    /// asynchronously and this method returns immediately, so errors raised
    /// after spawning cannot be returned until a browser harness exists.
    pub fn run(self) -> Result<(), EngineError>
    where
        G: 'static,
    {
        self.config.validate()?;
        winit_app::run(self)
    }

    pub(crate) fn window_config(&self) -> &WindowConfig {
        &self.config.window
    }

    fn advance_at(&mut self, timestamp: Instant) -> FrameInfo {
        let timing = &mut self.timing;
        let game = &mut self.game;
        timing.advance(timestamp, |tick| game.update(tick))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Engine;
    use crate::app::EngineConfig;
    use crate::app::frame::Instant;
    use crate::error::EngineError;
    use crate::game::{FrameInfo, GameState, TickInfo, WindowMetrics};

    #[derive(Default)]
    struct SpyGame {
        ticks: Vec<TickInfo>,
        rendered_alpha: Vec<f32>,
        resizes: Vec<WindowMetrics>,
        suspends: u32,
        resumes: u32,
        exits: u32,
    }

    impl GameState for SpyGame {
        fn update(&mut self, tick: &TickInfo) {
            self.ticks.push(*tick);
        }

        fn render(&mut self, alpha: f32) {
            self.rendered_alpha.push(alpha);
        }

        fn on_resize(&mut self, metrics: WindowMetrics) {
            self.resizes.push(metrics);
        }

        fn on_suspend(&mut self) {
            self.suspends += 1;
        }

        fn on_resume(&mut self) {
            self.resumes += 1;
        }

        fn on_exit(&mut self) {
            self.exits += 1;
        }
    }

    fn test_config() -> EngineConfig {
        EngineConfig {
            simulation_hz: 100,
            max_frame_delta: Duration::from_millis(100),
            max_ticks_per_frame: 5,
            ..EngineConfig::default()
        }
    }

    #[test]
    fn engine_drives_ticks_and_render_through_steppable_api() {
        let mut engine = Engine::with_config(test_config(), SpyGame::default());
        let base = Instant::now();

        let first = engine.advance_at(base);
        assert_eq!(first.alpha, 0.0);

        let frame = engine.advance_at(base + Duration::from_millis(25));
        engine.render(&frame);
        assert_eq!(frame.tick_index, 2);
        assert!((frame.alpha - 0.5).abs() < 1e-6);

        let game = &engine.game;
        assert_eq!(game.ticks.len(), 2);
        assert_eq!(game.rendered_alpha, vec![0.5]);
    }

    #[test]
    fn suspend_and_resume_reset_timing_and_notify_game() {
        let mut engine = Engine::with_config(test_config(), SpyGame::default());
        let base = Instant::now();
        engine.advance_at(base);
        engine.advance_at(base + Duration::from_millis(25));
        assert_eq!(engine.game.ticks.len(), 2);

        engine.suspend();
        engine.resume();
        // Paused time is ignored and the first post-resume frame has no tick.
        let frame = engine.advance_at(base + Duration::from_secs(5));
        assert_eq!(frame.tick_index, 2);
        assert_eq!(frame.alpha, 0.0);
        assert_eq!(engine.game.ticks.len(), 2);
        assert_eq!(engine.game.suspends, 1);
        assert_eq!(engine.game.resumes, 1);
    }

    #[test]
    fn resize_and_shutdown_forward_to_game() {
        let mut engine = Engine::with_config(test_config(), SpyGame::default());
        let metrics = WindowMetrics {
            physical_size: [1280, 720],
            logical_size: [1280.0, 720.0],
            scale_factor: 1.0,
        };

        engine.resize(metrics);
        engine.shutdown();
        engine.shutdown();

        assert_eq!(engine.game.resizes, vec![metrics]);
        assert_eq!(engine.game.exits, 1);
    }

    #[test]
    fn render_extracts_alpha_from_frame() {
        let mut engine = Engine::with_config(test_config(), SpyGame::default());
        let frame = FrameInfo {
            alpha: 0.25,
            tick_index: 1,
            simulation_elapsed: Duration::from_millis(10),
            render_frame: 1,
        };
        engine.render(&frame);
        assert_eq!(engine.game.rendered_alpha, vec![0.25]);
    }

    #[test]
    fn run_rejects_invalid_config_before_creating_event_loop() {
        let config = EngineConfig {
            simulation_hz: 0,
            ..EngineConfig::default()
        };
        let result = Engine::with_config(config, SpyGame::default()).run();
        assert!(matches!(result, Err(EngineError::InvalidConfig(_))));
    }
}
