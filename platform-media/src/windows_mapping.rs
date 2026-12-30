use lyricora_core::models::{PlaybackStatus, Track};

use crate::filter::PlayerFilter;

/// Windows `TimeSpan.Duration` uses 100-nanosecond ticks (`10_000_000` ticks = 1 second).
pub const SMTC_TICKS_PER_SECOND: f64 = 10_000_000.0;

/// Mirror of WinRT `GlobalSystemMediaTransportControlsSessionPlaybackStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SmtcPlaybackStatus {
    Closed,
    Opened,
    Changing,
    Stopped,
    Playing,
    Paused,
    #[default]
    Unknown,
}

/// Normalized snapshot of WinRT `GlobalSystemMediaTransportControlsSessionMediaProperties`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SmtcMediaProperties {
    pub title: String,
    pub artist: String,
    pub album_title: String,
}

/// Normalized snapshot of WinRT `GlobalSystemMediaTransportControlsSessionTimelineProperties`.
///
/// All values are expressed in Windows `TimeSpan` 100-nanosecond ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SmtcTimelineProperties {
    pub start_time_100ns: i64,
    pub end_time_100ns: i64,
    pub position_100ns: i64,
}

/// Maps an SMTC playback status enum into a normalized [`PlaybackStatus`].
pub fn parse_smtc_playback_status(status: SmtcPlaybackStatus) -> PlaybackStatus {
    match status {
        SmtcPlaybackStatus::Playing => PlaybackStatus::Playing,
        SmtcPlaybackStatus::Paused => PlaybackStatus::Paused,
        SmtcPlaybackStatus::Stopped | SmtcPlaybackStatus::Closed => PlaybackStatus::Stopped,
        SmtcPlaybackStatus::Opened | SmtcPlaybackStatus::Changing | SmtcPlaybackStatus::Unknown => {
            PlaybackStatus::Unknown
        }
    }
}

/// Converts Windows `TimeSpan` 100-nanosecond ticks into seconds, clamping negative values to `0.0`.
pub fn smtc_100ns_to_secs(ticks: i64) -> f64 {
    if ticks <= 0 {
        0.0
    } else {
        ticks as f64 / SMTC_TICKS_PER_SECOND
    }
}

/// Computes track duration in seconds from SMTC timeline bounds (`end - start`).
pub fn smtc_timeline_duration_secs(timeline: &SmtcTimelineProperties) -> f64 {
    smtc_100ns_to_secs(timeline.end_time_100ns.saturating_sub(timeline.start_time_100ns))
}

/// Computes playback position in seconds relative to `start_time_100ns`.
pub fn smtc_timeline_position_secs(timeline: &SmtcTimelineProperties) -> f64 {
    smtc_100ns_to_secs(timeline.position_100ns.saturating_sub(timeline.start_time_100ns))
}

/// Converts SMTC media and optional timeline properties into a core [`Track`].
///
/// SMTC does not expose a Spotify track ID or remote artwork URL, so this synthesizes a
/// deterministic ID from normalized metadata and sets `artwork_url: None` so desktop shells
/// fall back to `lyricora-core`'s iTunes Search lookup.
pub fn smtc_properties_to_track(
    props: &SmtcMediaProperties,
    timeline: Option<&SmtcTimelineProperties>,
) -> Option<Track> {
    let title = props.title.trim().to_string();
    let artist = props.artist.trim().to_string();
    if title.is_empty() && artist.is_empty() {
        return None;
    }

    let album = props.album_title.trim().to_string();
    let duration = timeline.map(smtc_timeline_duration_secs).unwrap_or(0.0);
    let id = format!(
        "smtc:{}|{}|{}|{}",
        artist.to_lowercase(),
        title.to_lowercase(),
        album.to_lowercase(),
        duration.round() as i64
    );

    Some(Track {
        id,
        title,
        artist,
        album,
        duration,
        artwork_url: None,
    })
}

/// Selects the first SMTC session index matching the configured [`PlayerFilter`].
pub fn select_matching_smtc_session<'a>(
    filter: PlayerFilter,
    app_ids: impl IntoIterator<Item = &'a str>,
) -> Option<usize> {
    app_ids
        .into_iter()
        .position(|app_id| filter.matches_smtc_app_id(app_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_smtc_playback_statuses() {
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Playing), PlaybackStatus::Playing);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Paused), PlaybackStatus::Paused);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Stopped), PlaybackStatus::Stopped);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Closed), PlaybackStatus::Stopped);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Opened), PlaybackStatus::Unknown);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Changing), PlaybackStatus::Unknown);
        assert_eq!(parse_smtc_playback_status(SmtcPlaybackStatus::Unknown), PlaybackStatus::Unknown);
    }

    #[test]
    fn converts_100ns_ticks_and_timeline_offsets() {
        assert_eq!(smtc_100ns_to_secs(-50), 0.0);
        assert_eq!(smtc_100ns_to_secs(0), 0.0);
        assert!((smtc_100ns_to_secs(15_500_000) - 1.55).abs() < 1e-6);

        let timeline = SmtcTimelineProperties {
            start_time_100ns: 100_000_000,  // 10s
            end_time_100ns: 2_100_000_000,  // 210s
            position_100ns: 520_000_000,    // 52s -> 42s relative
        };
        assert!((smtc_timeline_duration_secs(&timeline) - 200.0).abs() < 1e-6);
        assert!((smtc_timeline_position_secs(&timeline) - 42.0).abs() < 1e-6);

        let reversed = SmtcTimelineProperties {
            start_time_100ns: 500_000_000,
            end_time_100ns: 100_000_000,
            position_100ns: 50_000_000,
        };
        assert_eq!(smtc_timeline_duration_secs(&reversed), 0.0);
        assert_eq!(smtc_timeline_position_secs(&reversed), 0.0);
    }

    #[test]
    fn converts_smtc_media_properties_to_track() {
        let props = SmtcMediaProperties {
            title: "  Blinding Lights ".into(),
            artist: "The Weeknd".into(),
            album_title: "After Hours".into(),
        };
        let timeline = SmtcTimelineProperties {
            start_time_100ns: 0,
            end_time_100ns: 2_000_000_000, // 200s
            position_100ns: 450_000_000,   // 45s
        };

        let track = smtc_properties_to_track(&props, Some(&timeline)).unwrap();
        assert_eq!(track.id, "smtc:the weeknd|blinding lights|after hours|200");
        assert_eq!(track.title, "Blinding Lights");
        assert_eq!(track.artist, "The Weeknd");
        assert_eq!(track.album, "After Hours");
        assert!((track.duration - 200.0).abs() < 1e-6);
        assert!(track.artwork_url.is_none());
    }

    #[test]
    fn empty_smtc_properties_return_none() {
        let props = SmtcMediaProperties {
            title: "  ".into(),
            artist: "".into(),
            album_title: "Album Only".into(),
        };
        assert!(smtc_properties_to_track(&props, None).is_none());
    }

    #[test]
    fn selects_only_matching_spotify_session() {
        let filter = PlayerFilter::SpotifyOnly;
        let ids = [
            "chrome.exe",
            "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic",
            "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify",
        ];
        assert_eq!(select_matching_smtc_session(filter, ids), Some(2));

        let non_spotify = ["chrome.exe", "vlc.exe"];
        assert_eq!(select_matching_smtc_session(filter, non_spotify), None);
    }
}
