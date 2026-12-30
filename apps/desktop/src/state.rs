use lyricora_core::lrc::parse_lrc_str;
use lyricora_core::models::{
    LyricsPayload, PlaybackEvent, PlaybackSnapshot, PlaybackStatus, Track,
};
use lyricora_core::platform::{CorePlaybackState, PlaybackObserver};
use lyricora_core::sync::{active_line_index, interpolated_position, surrounding_lines};

/// Lifecycle state of the active track's lyrics in the desktop shell.
#[derive(Debug, Clone, PartialEq)]
pub enum LyricsLoadState {
    Idle,
    Loading,
    Loaded(LyricsPayload),
    Error(String),
}

/// Primary and secondary lines shown inside the Mini HUD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MiniHudLines {
    pub primary: String,
    pub secondary: Option<String>,
}

/// Pure, UI-toolkit-independent application state for the desktop shell.
#[derive(Debug, Clone)]
pub struct DesktopAppState {
    pub snapshot: PlaybackSnapshot,
    pub lyrics: LyricsLoadState,
    pub current_position_secs: f64,
    pub always_on_top: bool,
    pub use_native_blur: bool,
    pub click_through: bool,
    pub demo_mode: bool,
}

impl DesktopAppState {
    pub fn new(always_on_top: bool, use_native_blur: bool, demo_mode: bool) -> Self {
        Self {
            snapshot: PlaybackSnapshot::default(),
            lyrics: LyricsLoadState::Idle,
            current_position_secs: 0.0,
            always_on_top,
            use_native_blur,
            click_through: false,
            demo_mode,
        }
    }

    /// Feeds a normalized [`PlaybackEvent`] into `core_state`, refreshes the cached snapshot and
    /// interpolated position, and returns `Some(track)` if a new track needs lyrics loaded.
    pub fn apply_playback_event(
        &mut self,
        event: &PlaybackEvent,
        core_state: &CorePlaybackState,
        now_ns: u64,
    ) -> Option<Track> {
        let prev_track_id = self.snapshot.track.as_ref().map(|t| t.id.clone());

        core_state.on_event(event.clone());
        self.snapshot = core_state.snapshot();
        self.current_position_secs = interpolated_position(&self.snapshot, now_ns);

        match &self.snapshot.track {
            Some(track) if prev_track_id.as_deref() != Some(track.id.as_str()) => {
                self.lyrics = LyricsLoadState::Loading;
                Some(track.clone())
            }
            None if prev_track_id.is_some() => {
                self.lyrics = LyricsLoadState::Idle;
                None
            }
            _ => None,
        }
    }

    /// Advances the interpolated playback position using a host-supplied monotonic timestamp.
    pub fn tick(&mut self, now_ns: u64) {
        self.current_position_secs = interpolated_position(&self.snapshot, now_ns);
    }

    /// Stores a completed lyrics fetch if `track_id` still matches the currently playing track.
    pub fn apply_lyrics_result(
        &mut self,
        track_id: &str,
        result: Result<LyricsPayload, String>,
    ) {
        if self.snapshot.track.as_ref().map(|t| t.id.as_str()) != Some(track_id) {
            return;
        }
        self.lyrics = match result {
            Ok(payload) => LyricsLoadState::Loaded(payload),
            Err(message) => LyricsLoadState::Error(message),
        };
    }

    /// Returns a compact `"Artist — Title"` header string for the Mini HUD drag bar.
    pub fn track_header(&self) -> String {
        match &self.snapshot.track {
            Some(track) if !track.artist.is_empty() && !track.title.is_empty() => {
                format!("{} — {}", track.artist, track.title)
            }
            Some(track) if !track.title.is_empty() => track.title.clone(),
            Some(track) if !track.artist.is_empty() => track.artist.clone(),
            _ if self.demo_mode => "Lyricora Demo".to_string(),
            _ => "Waiting for Spotify".to_string(),
        }
    }

    /// Returns playback progress clamped to `[0.0, 1.0]`.
    pub fn progress_fraction(&self) -> f32 {
        if self.snapshot.track_duration_secs <= 0.0 || !self.current_position_secs.is_finite() {
            return 0.0;
        }
        (self.current_position_secs / self.snapshot.track_duration_secs).clamp(0.0, 1.0) as f32
    }

    /// Computes the active lyric line (and optional upcoming/status line) for the Mini HUD.
    pub fn mini_hud_lines(&self) -> MiniHudLines {
        if self.click_through {
            return MiniHudLines {
                primary: self.active_lyric_only(),
                secondary: Some("Click-through active (restoring in 5s…)".to_string()),
            };
        }

        match &self.lyrics {
            LyricsLoadState::Idle => MiniHudLines {
                primary: "Waiting for Spotify…".to_string(),
                secondary: Some(if self.demo_mode {
                    "Starting demo playback…".to_string()
                } else {
                    "Play a track in Spotify (or run with --demo)".to_string()
                }),
            },
            LyricsLoadState::Loading => MiniHudLines {
                primary: "Loading lyrics…".to_string(),
                secondary: None,
            },
            LyricsLoadState::Error(msg) => MiniHudLines {
                primary: "Lyrics unavailable".to_string(),
                secondary: Some(msg.clone()),
            },
            LyricsLoadState::Loaded(payload) => {
                if payload.is_instrumental {
                    return MiniHudLines {
                        primary: "♪ Instrumental ♪".to_string(),
                        secondary: None,
                    };
                }

                if payload.is_synced && !payload.lines.is_empty() {
                    let active_idx = active_line_index(payload, self.current_position_secs);
                    if let Some(idx) = active_idx {
                        let current = payload
                            .lines
                            .get(idx as usize)
                            .map(|l| l.raw_text.trim())
                            .filter(|s| !s.is_empty())
                            .unwrap_or("♪ … ♪")
                            .to_string();
                        let next = surrounding_lines(payload, Some(idx), 0, 1)
                            .next
                            .into_iter()
                            .next()
                            .map(|l| l.raw_text);
                        return MiniHudLines {
                            primary: current,
                            secondary: next,
                        };
                    }

                    // Before the first timestamped line starts.
                    let first = payload
                        .lines
                        .iter()
                        .find(|l| !l.raw_text.trim().is_empty())
                        .map(|l| l.raw_text.clone());
                    return MiniHudLines {
                        primary: "♪ … ♪".to_string(),
                        secondary: first,
                    };
                }

                if let Some(first) = payload
                    .lines
                    .iter()
                    .find(|l| !l.raw_text.trim().is_empty())
                {
                    return MiniHudLines {
                        primary: first.raw_text.clone(),
                        secondary: Some("Unsynced lyrics".to_string()),
                    };
                }

                MiniHudLines {
                    primary: "No synced lyrics found".to_string(),
                    secondary: None,
                }
            }
        }
    }

    fn active_lyric_only(&self) -> String {
        if let LyricsLoadState::Loaded(payload) = &self.lyrics {
            if payload.is_instrumental {
                return "♪ Instrumental ♪".to_string();
            }
            if payload.is_synced {
                if let Some(idx) = active_line_index(payload, self.current_position_secs) {
                    if let Some(line) = payload.lines.get(idx as usize) {
                        if !line.raw_text.trim().is_empty() {
                            return line.raw_text.clone();
                        }
                    }
                }
            }
        }
        "♪ … ♪".to_string()
    }

    pub fn is_playing(&self) -> bool {
        self.snapshot.status == PlaybackStatus::Playing
    }
}

/// Sample track and enhanced LRC lyrics used by `--demo` mode to exercise `lyricora-core` end-to-end
/// without requiring a running Spotify client.
pub fn demo_track_and_lyrics() -> (Track, LyricsPayload) {
    let duration = 24.0;
    let track = Track {
        id: "demo:track:midnight-neon".to_string(),
        title: "Midnight Neon (Demo)".to_string(),
        artist: "Lyricora Synth".to_string(),
        album: "Phase 4 Milestone A".to_string(),
        duration,
        artwork_url: None,
    };

    let lrc = "\
[00:00.50] <00:00.50>City <00:01.20>lights <00:01.90>reflect <00:02.60>across <00:03.20>the <00:03.60>glass
[00:04.50] <00:04.50>Every <00:05.20>echo <00:06.00>fades <00:06.80>into <00:07.50>the <00:08.00>bass
[00:09.00] <00:09.00>Floating <00:09.90>above <00:10.70>the <00:11.20>quiet <00:12.00>night
[00:13.50] <00:13.50>Dancing <00:14.30>through <00:15.10>the <00:15.70>midnight <00:16.70>neon <00:17.50>lights
[00:19.00] <00:19.00>Zero <00:19.80>Chromium, <00:20.80>native <00:21.60>Rust <00:22.40>in <00:22.90>flight
";

    let lines = parse_lrc_str(lrc, duration);
    let payload = LyricsPayload {
        lines,
        is_instrumental: false,
        is_synced: true,
        plain_lyrics: None,
    };

    (track, payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_mode_parses_synced_lyrics_and_advances_active_line() {
        let (track, payload) = demo_track_and_lyrics();
        assert!(payload.is_synced);
        assert_eq!(payload.lines.len(), 5);

        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(true, false, true);

        let new_track = app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: Some(track.clone()),
                position_secs: 0.0,
                now_ns: 1_000_000_000,
            },
            &core_state,
            1_000_000_000,
        );
        assert_eq!(new_track, Some(track.clone()));
        assert_eq!(app.lyrics, LyricsLoadState::Loading);

        app.apply_playback_event(
            &PlaybackEvent::PlaybackStateChanged {
                status: PlaybackStatus::Playing,
                position_secs: 0.0,
                now_ns: 1_000_000_000,
            },
            &core_state,
            1_000_000_000,
        );
        app.apply_lyrics_result(&track.id, Ok(payload));

        // Before first timestamp (0.2s): instrumental placeholder + first line preview
        app.tick(1_200_000_000);
        let pre = app.mini_hud_lines();
        assert_eq!(pre.primary, "♪ … ♪");
        assert_eq!(
            pre.secondary.as_deref(),
            Some("City lights reflect across the glass")
        );

        // At 14.0s: 4th line active, 5th line queued as secondary
        app.tick(15_000_000_000);
        let mid = app.mini_hud_lines();
        assert_eq!(mid.primary, "Dancing through the midnight neon lights");
        assert_eq!(
            mid.secondary.as_deref(),
            Some("Zero Chromium, native Rust in flight")
        );
        assert!((app.progress_fraction() - (14.0 / 24.0)).abs() < 1e-4);
    }

    #[test]
    fn stale_lyrics_result_is_ignored_after_track_switch() {
        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(true, false, false);

        let t1 = Track {
            id: "t1".into(),
            title: "First".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 100.0,
            artwork_url: None,
        };
        let t2 = Track {
            id: "t2".into(),
            title: "Second".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 120.0,
            artwork_url: None,
        };

        app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: Some(t1),
                position_secs: 0.0,
                now_ns: 100,
            },
            &core_state,
            100,
        );
        app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: Some(t2),
                position_secs: 0.0,
                now_ns: 200,
            },
            &core_state,
            200,
        );

        // Late arrival for t1 must not overwrite t2's Loading state
        app.apply_lyrics_result("t1", Ok(LyricsPayload::instrumental()));
        assert_eq!(app.lyrics, LyricsLoadState::Loading);

        app.apply_lyrics_result("t2", Ok(LyricsPayload::instrumental()));
        assert_eq!(app.mini_hud_lines().primary, "♪ Instrumental ♪");
    }

    #[test]
    fn clearing_track_resets_lyrics_to_idle() {
        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(true, false, false);
        let (track, payload) = demo_track_and_lyrics();

        app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: Some(track.clone()),
                position_secs: 5.0,
                now_ns: 1_000,
            },
            &core_state,
            1_000,
        );
        app.apply_lyrics_result(&track.id, Ok(payload));

        app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: None,
                position_secs: 0.0,
                now_ns: 2_000,
            },
            &core_state,
            2_000,
        );
        assert_eq!(app.lyrics, LyricsLoadState::Idle);
        assert_eq!(app.track_header(), "Waiting for Spotify");
    }
}
