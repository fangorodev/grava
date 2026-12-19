use std::time::Duration;

/// Information about a single fixed simulation tick.
///
/// `delta` is constant for the lifetime of an engine, and `elapsed` is
/// simulation time accumulated from executed ticks, never wall-clock time.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickInfo {
    /// Fixed duration of every simulation tick.
    pub delta: Duration,
    /// One-based index of the tick being executed.
    pub index: u64,
    /// Total simulation time elapsed after this tick completes.
    pub elapsed: Duration,
}

/// Information about the frame being rendered.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameInfo {
    /// Interpolation alpha in `[0, 1)` between the last and next simulation tick.
    pub alpha: f32,
    /// One-based index of the most recently executed simulation tick, or zero if
    /// no tick has executed yet.
    pub tick_index: u64,
    /// Total simulation time accumulated from executed ticks.
    pub simulation_elapsed: Duration,
    /// One-based counter of calls to [`crate::Engine::advance`].
    pub render_frame: u64,
}

/// Current window surface metrics reported to the game.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowMetrics {
    /// Window inner size in physical pixels.
    pub physical_size: [u32; 2],
    /// Window inner size in logical pixels.
    pub logical_size: [f32; 2],
    /// DPI scale factor applied to the window.
    pub scale_factor: f64,
}

/// Game callback interface driven by the engine.
///
/// The trait is object-safe. Simulation logic in [`GameState::update`] must
/// only use [`TickInfo`] and must not read wall-clock time or OS state.
pub trait GameState {
    /// Runs one fixed simulation tick.
    fn update(&mut self, _tick: &TickInfo) {}

    /// Renders a frame with the supplied interpolation alpha in `[0, 1)`.
    fn render(&mut self, _alpha: f32) {}

    /// Receives updated window metrics after a resize or DPI change.
    fn on_resize(&mut self, _metrics: WindowMetrics) {}

    /// Called when the host suspends the application.
    fn on_suspend(&mut self) {}

    /// Called when the host resumes the application.
    fn on_resume(&mut self) {}

    /// Called once when the engine shuts down.
    fn on_exit(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::GameState;

    #[test]
    fn game_state_is_object_safe() {
        fn drive(_game: &mut dyn GameState) {}

        struct DummyGame;
        impl GameState for DummyGame {}

        let mut game = DummyGame;
        drive(&mut game);
    }
}
