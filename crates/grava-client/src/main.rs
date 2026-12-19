#![forbid(unsafe_code)]

use grava_engine::{Engine, EngineError, GameState, TickInfo};

struct DummyGame;

impl GameState for DummyGame {
    fn update(&mut self, tick: &TickInfo) {
        if tick.index.is_multiple_of(60) {
            println!(
                "tick {} | simulation time {:?} | delta {:?}",
                tick.index, tick.elapsed, tick.delta
            );
        }
    }
}

fn main() -> Result<(), EngineError> {
    Engine::new(DummyGame).run()
}
