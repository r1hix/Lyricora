/// Canonical Linux MPRIS bus name for the Spotify desktop client.
pub const SPOTIFY_MPRIS_BUS_NAME: &str = "org.mpris.MediaPlayer2.spotify";

/// Prefix used when Spotify exposes an instance-qualified MPRIS bus name
/// (for example `org.mpris.MediaPlayer2.spotify.instance1234`).
const SPOTIFY_MPRIS_INSTANCE_PREFIX: &str = "org.mpris.MediaPlayer2.spotify.";

/// Returns `true` if a Linux D-Bus MPRIS bus name belongs to Spotify.
///
/// Matches exact `org.mpris.MediaPlayer2.spotify` or instance-qualified
/// `org.mpris.MediaPlayer2.spotify.<instance>`. Rejects other players
/// (including `org.mpris.MediaPlayer2.spotifyd` and `org.mpris.MediaPlayer2.vlc`).
pub fn is_spotify_mpris_bus_name(bus_name: &str) -> bool {
    bus_name == SPOTIFY_MPRIS_BUS_NAME || bus_name.starts_with(SPOTIFY_MPRIS_INSTANCE_PREFIX)
}

/// Returns `true` if a Windows SMTC `SourceAppUserModelId` belongs to Spotify.
///
/// Performs a case-insensitive substring check for `"spotify"`, matching both
/// Microsoft Store (`SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify`) and classic
/// desktop (`Spotify.exe`) identifiers.
pub fn is_spotify_smtc_app_id(app_id: &str) -> bool {
    app_id.to_ascii_lowercase().contains("spotify")
}

/// Player filtering policy applied by non-macOS media session observers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerFilter {
    /// Default parity with macOS: observe Spotify only.
    #[default]
    SpotifyOnly,
}

impl PlayerFilter {
    pub fn matches_mpris_bus_name(self, bus_name: &str) -> bool {
        match self {
            Self::SpotifyOnly => is_spotify_mpris_bus_name(bus_name),
        }
    }

    pub fn matches_smtc_app_id(self, app_id: &str) -> bool {
        match self {
            Self::SpotifyOnly => is_spotify_smtc_app_id(app_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mpris_filter_matches_spotify_only() {
        let filter = PlayerFilter::default();
        assert!(filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.spotify"));
        assert!(filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.spotify.instance42"));

        assert!(!filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.spotifyd"));
        assert!(!filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.Spotify"));
        assert!(!filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.vlc"));
        assert!(!filter.matches_mpris_bus_name("org.mpris.MediaPlayer2.firefox.instance_1"));
        assert!(!filter.matches_mpris_bus_name(""));
    }

    #[test]
    fn smtc_filter_matches_spotify_case_insensitively() {
        let filter = PlayerFilter::default();
        assert!(filter.matches_smtc_app_id("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
        assert!(filter.matches_smtc_app_id("Spotify.exe"));
        assert!(filter.matches_smtc_app_id("spotify"));
        assert!(filter.matches_smtc_app_id("SPOTIFY_DESKTOP"));

        assert!(!filter.matches_smtc_app_id("chrome.exe"));
        assert!(!filter.matches_smtc_app_id("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"));
        assert!(!filter.matches_smtc_app_id(""));
    }
}
