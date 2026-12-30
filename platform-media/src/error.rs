use thiserror::Error;

/// Errors produced by OS media session observers.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MediaError {
    #[error("unsupported platform: {platform} (macOS uses Swift SpotifyObserver)")]
    UnsupportedPlatform { platform: &'static str },
    #[error("media backend connection error: {message}")]
    Connection { message: String },
    #[error("media backend protocol error: {message}")]
    Protocol { message: String },
    #[error("media observer stopped")]
    Stopped,
}
