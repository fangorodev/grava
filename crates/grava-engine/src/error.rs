use std::fmt;

/// Fatal errors returned by the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The supplied engine configuration is invalid.
    InvalidConfig(String),
    /// The platform event loop could not be created or run.
    EventLoop(String),
    /// A window could not be created.
    Window(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(message) => {
                write!(formatter, "invalid engine configuration: {message}")
            }
            Self::EventLoop(message) => write!(formatter, "event loop error: {message}"),
            Self::Window(message) => write!(formatter, "window error: {message}"),
        }
    }
}

impl std::error::Error for EngineError {}

#[cfg(test)]
mod tests {
    use super::EngineError;

    #[test]
    fn display_includes_variant_context() {
        assert_eq!(
            EngineError::InvalidConfig("bad rate".to_owned()).to_string(),
            "invalid engine configuration: bad rate"
        );
        assert_eq!(
            EngineError::EventLoop("closed".to_owned()).to_string(),
            "event loop error: closed"
        );
        assert_eq!(
            EngineError::Window("denied".to_owned()).to_string(),
            "window error: denied"
        );
    }
}
