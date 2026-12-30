use lyricora_core::models::{PlaybackStatus, Track};

use crate::filter::PlayerFilter;

/// MPRIS D-Bus object path exposed by compliant media players.
pub const MPRIS_OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";

/// MPRIS D-Bus player interface name.
pub const MPRIS_PLAYER_INTERFACE: &str = "org.mpris.MediaPlayer2.Player";

/// Normalized representation of an MPRIS `Metadata` (`a{sv}`) dictionary.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MprisMetadata {
    pub track_id: Option<String>,
    pub title: Option<String>,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub length_micros: Option<i64>,
    pub art_url: Option<String>,
}

/// Action taken when `org.freedesktop.DBus.NameOwnerChanged` fires for an MPRIS bus name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MprisOwnerAction {
    Ignore,
    Attach { bus_name: String },
    Detach { bus_name: String },
}

/// Converts an MPRIS `PlaybackStatus` string into a normalized [`PlaybackStatus`].
pub fn parse_mpris_playback_status(raw: &str) -> PlaybackStatus {
    match raw.trim() {
        "Playing" => PlaybackStatus::Playing,
        "Paused" => PlaybackStatus::Paused,
        "Stopped" => PlaybackStatus::Stopped,
        _ => PlaybackStatus::Unknown,
    }
}

/// Converts an MPRIS timestamp/duration in microseconds to seconds, clamping negative values to `0.0`.
pub fn mpris_micros_to_secs(micros: i64) -> f64 {
    if micros <= 0 {
        0.0
    } else {
        micros as f64 / 1_000_000.0
    }
}

/// Normalizes an MPRIS `mpris:trackid` into a canonical track identifier.
///
/// Spotify on Linux commonly emits `/com/spotify/track/<id>`; this normalizes it to
/// `spotify:track:<id>` to match macOS. Falls back to a deterministic metadata-based ID
/// when the player omits `mpris:trackid`.
pub fn normalize_mpris_track_id(
    raw_id: Option<&str>,
    artist: &str,
    title: &str,
    album: &str,
    duration_secs: f64,
) -> String {
    if let Some(id) = raw_id.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(suffix) = id.strip_prefix("/com/spotify/track/") {
            if !suffix.is_empty() {
                return format!("spotify:track:{suffix}");
            }
        }
        return id.to_string();
    }

    format!(
        "mpris:{}|{}|{}|{}",
        artist.trim().to_lowercase(),
        title.trim().to_lowercase(),
        album.trim().to_lowercase(),
        duration_secs.round() as i64
    )
}

/// Converts parsed [`MprisMetadata`] into a core [`Track`].
///
/// Returns `None` when both title and artists are empty (e.g. idle or clearing state).
pub fn mpris_metadata_to_track(meta: &MprisMetadata) -> Option<Track> {
    let title = meta.title.as_deref().unwrap_or("").trim().to_string();
    let artist = meta
        .artists
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");

    if title.is_empty() && artist.is_empty() {
        return None;
    }

    let album = meta.album.as_deref().unwrap_or("").trim().to_string();
    let duration = meta.length_micros.map(mpris_micros_to_secs).unwrap_or(0.0);
    let artwork_url = meta
        .art_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let id = normalize_mpris_track_id(meta.track_id.as_deref(), &artist, &title, &album, duration);

    Some(Track {
        id,
        title,
        artist,
        album,
        duration,
        artwork_url,
    })
}

/// Classifies a D-Bus `NameOwnerChanged` signal according to the active [`PlayerFilter`].
pub fn classify_mpris_owner_change(
    filter: PlayerFilter,
    bus_name: &str,
    new_owner: &str,
) -> MprisOwnerAction {
    if !filter.matches_mpris_bus_name(bus_name) {
        return MprisOwnerAction::Ignore;
    }
    if new_owner.is_empty() {
        MprisOwnerAction::Detach {
            bus_name: bus_name.to_string(),
        }
    } else {
        MprisOwnerAction::Attach {
            bus_name: bus_name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mpris_playback_status_values() {
        assert_eq!(parse_mpris_playback_status("Playing"), PlaybackStatus::Playing);
        assert_eq!(parse_mpris_playback_status("Paused"), PlaybackStatus::Paused);
        assert_eq!(parse_mpris_playback_status("Stopped"), PlaybackStatus::Stopped);
        assert_eq!(parse_mpris_playback_status(" Stopped "), PlaybackStatus::Stopped);
        assert_eq!(parse_mpris_playback_status("Buffering"), PlaybackStatus::Unknown);
        assert_eq!(parse_mpris_playback_status(""), PlaybackStatus::Unknown);
    }

    #[test]
    fn converts_micros_to_secs_and_clamps_negative() {
        assert_eq!(mpris_micros_to_secs(-100), 0.0);
        assert_eq!(mpris_micros_to_secs(0), 0.0);
        assert!((mpris_micros_to_secs(185_500_000) - 185.5).abs() < 1e-6);
    }

    #[test]
    fn converts_spotify_mpris_metadata_to_track() {
        let meta = MprisMetadata {
            track_id: Some("/com/spotify/track/4uLU6hMCjMI75M1A2tKUQC".into()),
            title: Some("  Never Gonna Give You Up ".into()),
            artists: vec!["Rick Astley".into(), " ".into(), "Featured".into()],
            album: Some("Whenever You Need Somebody".into()),
            length_micros: Some(213_000_000),
            art_url: Some("https://i.scdn.co/image/abc123".into()),
        };

        let track = mpris_metadata_to_track(&meta).unwrap();
        assert_eq!(track.id, "spotify:track:4uLU6hMCjMI75M1A2tKUQC");
        assert_eq!(track.title, "Never Gonna Give You Up");
        assert_eq!(track.artist, "Rick Astley, Featured");
        assert_eq!(track.album, "Whenever You Need Somebody");
        assert!((track.duration - 213.0).abs() < 1e-6);
        assert_eq!(track.artwork_url.as_deref(), Some("https://i.scdn.co/image/abc123"));
    }

    #[test]
    fn metadata_without_track_id_uses_deterministic_fallback_and_strips_blank_art() {
        let meta = MprisMetadata {
            track_id: None,
            title: Some("Song".into()),
            artists: vec!["Artist".into()],
            album: Some("Album".into()),
            length_micros: Some(120_400_000),
            art_url: Some("   ".into()),
        };

        let track = mpris_metadata_to_track(&meta).unwrap();
        assert_eq!(track.id, "mpris:artist|song|album|120");
        assert!(track.artwork_url.is_none());
    }

    #[test]
    fn empty_metadata_returns_none() {
        let meta = MprisMetadata {
            track_id: Some("/com/spotify/track/empty".into()),
            title: Some("   ".into()),
            artists: vec![],
            album: None,
            length_micros: Some(0),
            art_url: None,
        };
        assert!(mpris_metadata_to_track(&meta).is_none());
    }

    #[test]
    fn classifies_owner_changes_with_spotify_filter() {
        let filter = PlayerFilter::SpotifyOnly;
        assert_eq!(
            classify_mpris_owner_change(filter, "org.mpris.MediaPlayer2.spotify", ":1.42"),
            MprisOwnerAction::Attach {
                bus_name: "org.mpris.MediaPlayer2.spotify".into(),
            }
        );
        assert_eq!(
            classify_mpris_owner_change(filter, "org.mpris.MediaPlayer2.spotify", ""),
            MprisOwnerAction::Detach {
                bus_name: "org.mpris.MediaPlayer2.spotify".into(),
            }
        );
        assert_eq!(
            classify_mpris_owner_change(filter, "org.mpris.MediaPlayer2.vlc", ":1.99"),
            MprisOwnerAction::Ignore
        );
        assert_eq!(
            classify_mpris_owner_change(filter, "org.mpris.MediaPlayer2.spotifyd", ":1.10"),
            MprisOwnerAction::Ignore
        );
    }
}
