use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use super::config::WindowConfig;
use super::engine::Engine;
use crate::error::EngineError;
use crate::game::{GameState, WindowMetrics};

/// Runs the engine with the built-in winit host.
pub(super) fn run<G: GameState + 'static>(engine: Engine<G>) -> Result<(), EngineError> {
    let window_config = engine.window_config().clone();
    let event_loop = EventLoop::new().map_err(|error| EngineError::EventLoop(error.to_string()))?;
    event_loop.set_control_flow(ControlFlow::Poll);

    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut app = WinitApp::new(engine, window_config);
        let result = event_loop.run_app(&mut app);
        if let Some(error) = app.take_error() {
            return Err(error);
        }
        result.map_err(|error| EngineError::EventLoop(error.to_string()))
    }

    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;

        let app = WinitApp::new(engine, window_config);
        event_loop.spawn_app(app);
        Ok(())
    }
}

fn window_metrics(window: &Window, scale_factor: Option<f64>) -> WindowMetrics {
    let scale_factor = scale_factor.unwrap_or_else(|| window.scale_factor());
    let size = window.inner_size();
    let divisor = if scale_factor > 0.0 {
        scale_factor as f32
    } else {
        1.0
    };
    WindowMetrics {
        physical_size: [size.width, size.height],
        logical_size: [size.width as f32 / divisor, size.height as f32 / divisor],
        scale_factor,
    }
}

/// Private winit adapter that owns the window and drives the steppable engine.
struct WinitApp<G: GameState> {
    engine: Engine<G>,
    window_config: WindowConfig,
    window: Option<Window>,
    metrics: WindowMetrics,
    suspended: bool,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    error: Option<EngineError>,
}

impl<G: GameState> WinitApp<G> {
    fn new(engine: Engine<G>, window_config: WindowConfig) -> Self {
        Self {
            engine,
            window_config,
            window: None,
            metrics: WindowMetrics {
                physical_size: [0, 0],
                logical_size: [0.0, 0.0],
                scale_factor: 1.0,
            },
            suspended: false,
            error: None,
        }
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) -> Result<(), EngineError> {
        let attributes = Window::default_attributes()
            .with_title(self.window_config.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.window_config.width),
                f64::from(self.window_config.height),
            ))
            .with_resizable(self.window_config.resizable);

        #[cfg(target_arch = "wasm32")]
        let attributes = {
            use winit::platform::web::WindowAttributesExtWebSys;
            attributes.with_append(true)
        };

        let window = event_loop
            .create_window(attributes)
            .map_err(|error| EngineError::Window(error.to_string()))?;
        self.metrics = window_metrics(&window, None);
        self.window = Some(window);
        Ok(())
    }

    fn handle_resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Ignore redundant resumes while the window already exists and is active.
        if self.window.is_some() && !self.suspended {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            return;
        }

        if self.window.is_none() {
            if let Err(error) = self.create_window(event_loop) {
                self.error = Some(error);
                event_loop.exit();
                return;
            }
        } else if let Some(window) = &self.window {
            self.metrics = window_metrics(window, None);
        }

        self.suspended = false;
        self.engine.resume();
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn handle_suspended(&mut self) {
        if self.suspended {
            return;
        }
        self.suspended = true;
        self.engine.suspend();
    }

    fn handle_resize(&mut self, scale_factor: Option<f64>) {
        if let Some(window) = &self.window {
            self.metrics = window_metrics(window, scale_factor);
            self.engine.resize(self.metrics);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn take_error(&mut self) -> Option<EngineError> {
        self.error.take()
    }
}

impl<G: GameState> ApplicationHandler for WinitApp<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.handle_resumed(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.handle_suspended();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = &self.window else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => self.handle_resize(None),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.handle_resize(Some(scale_factor));
            }
            WindowEvent::RedrawRequested => {
                let frame = self.engine.advance();
                self.engine.render(&frame);
            }
            WindowEvent::Destroyed => {
                self.window = None;
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if !self.suspended
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.engine.shutdown();
    }
}
