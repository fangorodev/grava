use std::time::Duration;

use crate::error::EngineError;

/// Window creation settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowConfig {
    /// Window title.
    pub title: String,
    /// Initial logical width in pixels.
    pub width: u32,
    /// Initial logical height in pixels.
    pub height: u32,
    /// Whether the window can be resized by the user.
    pub resizable: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "Grava".to_owned(),
            width: 960,
            height: 540,
            resizable: true,
        }
    }
}

impl WindowConfig {
    /// Validates the window configuration.
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.width == 0 {
            return Err(EngineError::InvalidConfig(
                "window.width must be greater than zero".to_owned(),
            ));
        }
        if self.height == 0 {
            return Err(EngineError::InvalidConfig(
                "window.height must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Engine timing and window configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineConfig {
    /// Window settings used by the convenience host.
    pub window: WindowConfig,
    /// Fixed simulation rate in ticks per second.
    pub simulation_hz: u32,
    /// Maximum real time consumed by a single [`crate::Engine::advance`] call.
    pub max_frame_delta: Duration,
    /// Maximum number of simulation ticks executed per [`crate::Engine::advance`] call.
    pub max_ticks_per_frame: u32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window: WindowConfig::default(),
            simulation_hz: 60,
            max_frame_delta: Duration::from_millis(100),
            max_ticks_per_frame: 5,
        }
    }
}

impl EngineConfig {
    /// Validates the configuration, returning an [`EngineError::InvalidConfig`]
    /// for invalid values.
    pub fn validate(&self) -> Result<(), EngineError> {
        if self.simulation_hz == 0 || (Duration::from_secs(1) / self.simulation_hz).is_zero() {
            return Err(EngineError::InvalidConfig(
                "simulation_hz must be between 1 and 1000000000".to_owned(),
            ));
        }
        if self.max_frame_delta.is_zero() {
            return Err(EngineError::InvalidConfig(
                "max_frame_delta must be greater than zero".to_owned(),
            ));
        }
        if self.max_ticks_per_frame == 0 {
            return Err(EngineError::InvalidConfig(
                "max_ticks_per_frame must be greater than zero".to_owned(),
            ));
        }
        self.window.validate()
    }

    /// Returns the fixed tick duration for this configuration.
    ///
    /// Invalid rates fall back to the default 60 Hz so that infallible engine
    /// construction cannot panic; [`Self::validate`] reports the actual error.
    pub(crate) fn fixed_delta(&self) -> Duration {
        if self.simulation_hz == 0 {
            return Duration::from_secs(1) / 60;
        }
        let delta = Duration::from_secs(1) / self.simulation_hz;
        if delta.is_zero() {
            Duration::from_secs(1) / 60
        } else {
            delta
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{EngineConfig, WindowConfig};
    use crate::error::EngineError;

    #[test]
    fn defaults_match_module_contract() {
        let config = EngineConfig::default();
        assert_eq!(config.simulation_hz, 60);
        assert_eq!(config.max_frame_delta, Duration::from_millis(100));
        assert_eq!(config.max_ticks_per_frame, 5);
        assert_eq!(config.window, WindowConfig::default());
        assert_eq!(config.window.title, "Grava");
        assert_eq!(config.window.width, 960);
        assert_eq!(config.window.height, 540);
        assert!(config.window.resizable);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn fixed_delta_uses_configured_rate() {
        let config = EngineConfig::default();
        assert_eq!(config.fixed_delta(), Duration::from_secs(1) / 60);

        let config = EngineConfig {
            simulation_hz: 100,
            ..EngineConfig::default()
        };
        assert_eq!(config.fixed_delta(), Duration::from_millis(10));

        let config = EngineConfig {
            simulation_hz: 0,
            ..EngineConfig::default()
        };
        assert_eq!(config.fixed_delta(), Duration::from_secs(1) / 60);
    }

    #[test]
    fn validation_rejects_invalid_values() {
        let config = EngineConfig {
            simulation_hz: 0,
            ..EngineConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));

        let config = EngineConfig {
            simulation_hz: 1_000_000_001,
            ..EngineConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));

        let config = EngineConfig {
            max_frame_delta: Duration::ZERO,
            ..EngineConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));

        let config = EngineConfig {
            max_ticks_per_frame: 0,
            ..EngineConfig::default()
        };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));

        let config = EngineConfig::default();
        let mut window = config.window.clone();
        window.width = 0;
        let config = EngineConfig { window, ..config };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));

        let config = EngineConfig::default();
        let mut window = config.window.clone();
        window.height = 0;
        let config = EngineConfig { window, ..config };
        assert!(matches!(
            config.validate(),
            Err(EngineError::InvalidConfig(_))
        ));
    }

    #[test]
    fn config_validation_errors_are_descriptive() {
        let config = EngineConfig {
            simulation_hz: 0,
            ..EngineConfig::default()
        };
        let error = config.validate().expect_err("zero rate must fail");
        assert!(error.to_string().contains("simulation_hz"));

        let window_config = WindowConfig {
            width: 0,
            ..WindowConfig::default()
        };
        let error = window_config.validate().expect_err("zero width must fail");
        assert!(error.to_string().contains("window.width"));
    }
}
