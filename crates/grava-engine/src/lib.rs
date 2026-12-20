#![forbid(unsafe_code)]
#![doc = "Grava engine core: application lifecycle, fixed timestep, and window host."]

mod app;
mod error;
mod game;

pub use app::{Engine, EngineConfig, WindowConfig};
pub use error::EngineError;
pub use game::{FrameInfo, GameState, TickInfo, WindowMetrics};
