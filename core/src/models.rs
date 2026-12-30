use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error type shared across the Rust core and exposed over UniFFI.
#[derive(Debug, Error, Clone, PartialEq, Eq, uniffi::Error)]
pub enum CoreError {
    #[error("network error: {message}")]
    Network { message: String },
    #[error("invalid response: {message}")]
    InvalidResponse { message: String },
    #[error("cache error: {message}")]
    Cache { message: String },
    #[error("runtime error: {message}")]
    Runtime { message: String },
    #[error("request cancelled")]
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, uniffi::Enum)]
pub enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
    #[default]
    Unknown,
}

impl PlaybackStatus {
    pub fn is_playing(self) -> bool {
        matches!(self, Self::Playing)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
    pub artwork_url: Option<String>,
}

impl Track {
    /// Returns a normalized cache key matching the spec: `artist|title|album|duration`.
    pub fn cache_key(&self) -> String {
        fn norm(s: &str) -> String {
            s.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
        }
        format!(
            "{}|{}|{}|{}",
            norm(&self.artist),
            norm(&self.title),
            norm(&self.album),
            self.duration.round() as i64
        )
    }

    pub fn placeholder() -> Self {
        Self {
            id: "placeholder".to_string(),
            title: "Waiting for Spotify".to_string(),
            artist: "Play a song in Spotify to begin".to_string(),
            album: "Lyricora".to_string(),
            duration: 210.0,
            artwork_url: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct LyricWord {
    pub id: String,
    pub text: String,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct LyricLine {
    pub id: String,
    pub start_time: f64,
    pub end_time: f64,
    pub raw_text: String,
    pub words: Vec<LyricWord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct LyricsPayload {
    pub lines: Vec<LyricLine>,
    pub is_instrumental: bool,
    pub is_synced: bool,
    pub plain_lyrics: Option<String>,
}

impl LyricsPayload {
    pub fn empty() -> Self {
        Self {
            lines: Vec::new(),
            is_instrumental: false,
            is_synced: false,
            plain_lyrics: None,
        }
    }

    pub fn instrumental() -> Self {
        Self {
            lines: vec![LyricLine {
                id: "instrumental-0".to_string(),
                start_time: 0.0,
                end_time: 9999.0,
                raw_text: "♪ Instrumental ♪".to_string(),
                words: Vec::new(),
            }],
            is_instrumental: true,
            is_synced: true,
            plain_lyrics: Some("♪ Instrumental ♪".to_string()),
        }
    }

    pub fn is_positive(&self) -> bool {
        self.is_instrumental || self.is_synced || !self.lines.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct SurroundingLines {
    pub past: Vec<LyricLine>,
    pub next: Vec<LyricLine>,
}

/// Core-only playback snapshot calibrated with a host-supplied monotonic timestamp (`anchor_time_ns`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default, uniffi::Record)]
pub struct PlaybackSnapshot {
    pub status: PlaybackStatus,
    pub track: Option<Track>,
    pub anchor_position_secs: f64,
    pub anchor_time_ns: u64,
    pub track_duration_secs: f64,
}

/// Normalized playback events pushed from OS media observers into `lyricora-core`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum PlaybackEvent {
    TrackChanged {
        track: Option<Track>,
        position_secs: f64,
        now_ns: u64,
    },
    PlaybackStateChanged {
        status: PlaybackStatus,
        position_secs: f64,
        now_ns: u64,
    },
    PositionUpdated {
        position_secs: f64,
        now_ns: u64,
    },
}
