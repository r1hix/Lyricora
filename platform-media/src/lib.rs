pub mod adapter;
pub mod error;
pub mod filter;
pub mod linux_mapping;
pub mod windows_mapping;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "windows")]
pub mod windows;

pub use adapter::{
    poll_once, sanitize_position_secs, MediaEventEmitter, MediaSessionAdapter, MonotonicClock,
    NormalizedMediaState, SystemMonotonicClock,
};
pub use error::MediaError;
pub use filter::{
    is_spotify_mpris_bus_name, is_spotify_smtc_app_id, PlayerFilter, SPOTIFY_MPRIS_BUS_NAME,
};
pub use lyricora_core::models::{PlaybackEvent, PlaybackSnapshot, PlaybackStatus, Track};
pub use lyricora_core::platform::{CorePlaybackState, PlaybackObserver};

/// Returns the identifier of the native OS media backend compiled for the current target.
///
/// macOS intentionally returns `"unsupported"` because playback observation stays in Swift
/// (`SpotifyObserver`).
pub fn current_platform_backend_name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux-mpris"
    } else if cfg!(target_os = "windows") {
        "windows-smtc"
    } else {
        "unsupported"
    }
}

/// Returns `true` when the current target has a Rust OS media session backend.
pub fn is_native_backend_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "windows"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_backend_name_matches_target_os() {
        #[cfg(target_os = "macos")]
        {
            assert_eq!(current_platform_backend_name(), "unsupported");
            assert!(!is_native_backend_supported());
        }
        #[cfg(target_os = "linux")]
        {
            assert_eq!(current_platform_backend_name(), "linux-mpris");
            assert!(is_native_backend_supported());
        }
        #[cfg(target_os = "windows")]
        {
            assert_eq!(current_platform_backend_name(), "windows-smtc");
            assert!(is_native_backend_supported());
        }
    }
}
