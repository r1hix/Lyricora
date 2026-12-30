use lyricora_core::lrc::parse_lrc_str;
use lyricora_core::models::{
    LyricsPayload, PlaybackEvent, PlaybackSnapshot, PlaybackStatus, Track,
};
use lyricora_core::platform::{CorePlaybackState, PlaybackObserver};
use lyricora_core::sync::{
    active_line_index, interpolated_position, line_is_past, surrounding_lines,
};

use crate::settings::ViewMode;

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

/// Visual state of a single lyric line inside the Full Overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyricLinePhase {
    Past,
    Active,
    Future,
}

/// Display item for one line in the Full Overlay scrolling lyrics list.
#[derive(Debug, Clone, PartialEq)]
pub struct FullOverlayLine {
    pub index: usize,
    pub text: String,
    pub start_time: f64,
    pub phase: LyricLinePhase,
}

/// Pure, UI-toolkit-independent application state for the desktop shell.
#[derive(Debug, Clone)]
pub struct DesktopAppState {
    pub snapshot: PlaybackSnapshot,
    pub lyrics: LyricsLoadState,
    pub current_position_secs: f64,
    pub view_mode: ViewMode,
    pub always_on_top: bool,
    pub use_native_blur: bool,
    pub click_through: bool,
    pub demo_mode: bool,
    last_scrolled_line: Option<u32>,
}

impl DesktopAppState {
    pub fn new(
        view_mode: ViewMode,
        always_on_top: bool,
        use_native_blur: bool,
        demo_mode: bool,
    ) -> Self {
        Self {
            snapshot: PlaybackSnapshot::default(),
            lyrics: LyricsLoadState::Idle,
            current_position_secs: 0.0,
            view_mode,
            always_on_top,
            use_native_blur,
            click_through: false,
            demo_mode,
            last_scrolled_line: None,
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
                self.last_scrolled_line = None;
                Some(track.clone())
            }
            None if prev_track_id.is_some() => {
                self.lyrics = LyricsLoadState::Idle;
                self.last_scrolled_line = None;
                None
            }
            _ => None,
        }
    }

    /// Advances the interpolated playback position using a host-supplied monotonic timestamp.
    pub fn tick(&mut self, now_ns: u64) {
        self.current_position_secs = interpolated_position(&self.snapshot, now_ns);
    }

    /// Seeks demo playback directly to `position_secs` (used by click-to-seek in `--demo` mode).
    pub fn seek_demo_to(
        &mut self,
        position_secs: f64,
        core_state: &CorePlaybackState,
        now_ns: u64,
    ) {
        if !self.demo_mode {
            return;
        }
        let clamped = position_secs.clamp(0.0, self.snapshot.track_duration_secs.max(0.0));
        let event = PlaybackEvent::PositionUpdated {
            position_secs: clamped,
            now_ns,
        };
        core_state.on_event(event);
        self.snapshot = core_state.snapshot();
        self.current_position_secs = clamped;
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
        self.last_scrolled_line = None;
        self.lyrics = match result {
            Ok(payload) => LyricsLoadState::Loaded(payload),
            Err(message) => LyricsLoadState::Error(message),
        };
    }

    /// Returns a compact `"Artist — Title"` header string for the drag bar.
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

    /// Returns the currently active synced lyric line index, if any.
    pub fn active_synced_line_index(&self) -> Option<u32> {
        if let LyricsLoadState::Loaded(payload) = &self.lyrics {
            if payload.is_synced && !payload.lines.is_empty() {
                return active_line_index(payload, self.current_position_secs);
            }
        }
        None
    }

    /// Returns a normalized `[0.0, 1.0]` vertical scroll target when the active line changes in
    /// Full Overlay mode (or `None` when no scroll update is needed).
    pub fn next_auto_scroll_offset(&mut self, force: bool) -> Option<f32> {
        let LyricsLoadState::Loaded(payload) = &self.lyrics else {
            return None;
        };
        if !payload.is_synced || payload.lines.is_empty() {
            return None;
        }
        let active_idx = active_line_index(payload, self.current_position_secs)?;
        if !force && self.last_scrolled_line == Some(active_idx) {
            return None;
        }
        self.last_scrolled_line = Some(active_idx);

        let denom = (payload.lines.len().saturating_sub(1)).max(1) as f32;
        Some((active_idx as f32 / denom).clamp(0.0, 1.0))
    }

    /// Builds the ordered list of display lines for the Full Overlay scrollable view.
    pub fn full_overlay_lines(&self) -> Vec<FullOverlayLine> {
        let LyricsLoadState::Loaded(payload) = &self.lyrics else {
            return Vec::new();
        };
        if payload.is_instrumental || payload.lines.is_empty() {
            return Vec::new();
        }

        if !payload.is_synced {
            return payload
                .lines
                .iter()
                .enumerate()
                .filter(|(_, line)| !line.raw_text.trim().is_empty())
                .map(|(index, line)| FullOverlayLine {
                    index,
                    text: line.raw_text.clone(),
                    start_time: line.start_time,
                    phase: LyricLinePhase::Future,
                })
                .collect();
        }

        let active_idx = active_line_index(payload, self.current_position_secs).map(|i| i as usize);
        payload
            .lines
            .iter()
            .enumerate()
            .filter(|(_, line)| !line.raw_text.trim().is_empty())
            .map(|(index, line)| {
                let phase = if active_idx == Some(index) {
                    LyricLinePhase::Active
                } else if active_idx.map(|a| index < a).unwrap_or_else(|| {
                    line_is_past(line, self.current_position_secs)
                }) {
                    LyricLinePhase::Past
                } else {
                    LyricLinePhase::Future
                };
                FullOverlayLine {
                    index,
                    text: line.raw_text.clone(),
                    start_time: line.start_time,
                    phase,
                }
            })
            .collect()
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
    let duration = 42.0;
    let track = Track {
        id: "demo:track:midnight-neon".to_string(),
        title: "Midnight Neon (Demo)".to_string(),
        artist: "Lyricora Synth".to_string(),
        album: "Phase 4 Desktop Shell".to_string(),
        duration,
        artwork_url: None,
    };

    let lrc = "\
[00:00.50] <00:00.50>City <00:01.20>lights <00:01.90>reflect <00:02.60>across <00:03.20>the <00:03.60>glass
[00:04.50] <00:04.50>Every <00:05.20>echo <00:06.00>fades <00:06.80>into <00:07.50>the <00:08.00>bass
[00:09.00] <00:09.00>Floating <00:09.90>above <00:10.70>the <00:11.20>quiet <00:12.00>night
[00:13.50] <00:13.50>Dancing <00:14.30>through <00:15.10>the <00:15.70>midnight <00:16.70>neon <00:17.50>lights
[00:19.00] <00:19.00>Zero <00:19.80>Chromium, <00:20.80>native <00:21.60>Rust <00:22.40>in <00:22.90>flight
[00:24.00] <00:24.00>Scroll <00:24.70>the <00:25.20>verse <00:26.00>in <00:26.60>crystal <00:27.40>clarity
[00:28.50] <00:28.50>Every <00:29.20>beat <00:29.90>locked <00:30.60>to <00:31.20>the <00:31.80>monotonic <00:32.60>clock
[00:33.50] <00:33.50>Soft <00:34.20>horizon <00:35.10>glowing <00:36.00>through <00:36.80>the <00:37.30>dark
[00:38.00] <00:38.00>Until <00:38.80>the <00:39.40>next <00:40.00>song <00:40.80>begins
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
        assert_eq!(payload.lines.len(), 9);

        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(ViewMode::MiniHud, true, false, true);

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
        assert!((app.progress_fraction() - (14.0 / 42.0)).abs() < 1e-4);
    }

    #[test]
    fn full_overlay_classifies_past_active_future_and_deduplicates_scroll() {
        let (track, payload) = demo_track_and_lyrics();
        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(ViewMode::FullOverlay, true, false, true);

        app.apply_playback_event(
            &PlaybackEvent::TrackChanged {
                track: Some(track.clone()),
                position_secs: 14.0,
                now_ns: 1_000_000_000,
            },
            &core_state,
            1_000_000_000,
        );
        app.apply_lyrics_result(&track.id, Ok(payload));

        let lines = app.full_overlay_lines();
        assert_eq!(lines.len(), 9);
        assert_eq!(lines[0].phase, LyricLinePhase::Past);
        assert_eq!(lines[2].phase, LyricLinePhase::Past);
        assert_eq!(lines[3].phase, LyricLinePhase::Active);
        assert_eq!(lines[4].phase, LyricLinePhase::Future);
        assert_eq!(app.active_synced_line_index(), Some(3));

        // First scroll check returns normalized offset 3 / 8 = 0.375
        let offset = app.next_auto_scroll_offset(false).unwrap();
        assert!((offset - 0.375).abs() < 1e-5);
        // Same active line does not re-trigger scroll unless forced
        assert!(app.next_auto_scroll_offset(false).is_none());
        assert!(app.next_auto_scroll_offset(true).is_some());

        // Click-to-seek in demo mode advances active line and produces a new scroll offset
        app.seek_demo_to(29.0, &core_state, 2_000_000_000);
        assert_eq!(app.active_synced_line_index(), Some(6));
        let next_offset = app.next_auto_scroll_offset(false).unwrap();
        assert!((next_offset - 0.75).abs() < 1e-5);
    }

    #[test]
    fn stale_lyrics_result_is_ignored_after_track_switch() {
        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(ViewMode::MiniHud, true, false, false);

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

        app.apply_lyrics_result("t1", Ok(LyricsPayload::instrumental()));
        assert_eq!(app.lyrics, LyricsLoadState::Loading);

        app.apply_lyrics_result("t2", Ok(LyricsPayload::instrumental()));
        assert_eq!(app.mini_hud_lines().primary, "♪ Instrumental ♪");
    }

    #[test]
    fn clearing_track_resets_lyrics_to_idle() {
        let core_state = CorePlaybackState::new();
        let mut app = DesktopAppState::new(ViewMode::MiniHud, true, false, false);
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
