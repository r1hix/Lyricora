use std::time::Instant;

use lyricora_core::models::{PlaybackEvent, PlaybackStatus, Track};
use lyricora_core::platform::PlaybackObserver;

use crate::error::MediaError;

/// Source of monotonic nanosecond timestamps supplied to `lyricora-core`.
///
/// Production observers use [`SystemMonotonicClock`]; tests inject a deterministic fake clock.
pub trait MonotonicClock: Send + Sync {
    fn now_ns(&self) -> u64;
}

/// Monotonic clock anchored at construction using `std::time::Instant`.
#[derive(Debug)]
pub struct SystemMonotonicClock {
    origin: Instant,
}

impl SystemMonotonicClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for SystemMonotonicClock {
    fn now_ns(&self) -> u64 {
        self.origin
            .elapsed()
            .as_nanos()
            .min(u64::MAX as u128) as u64
    }
}

/// Normalized media state read from an OS media session before diffing into core events.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NormalizedMediaState {
    pub track: Option<Track>,
    pub status: PlaybackStatus,
    pub position_secs: f64,
}

/// Trait implemented by synchronous media session adapters and trait-based mocks.
pub trait MediaSessionAdapter: Send {
    fn source_name(&self) -> &'static str;

    /// Returns the latest normalized media snapshot, or `Ok(None)` when no matching player is active.
    fn poll_snapshot(&mut self) -> Result<Option<NormalizedMediaState>, MediaError>;
}

/// Clamps invalid, negative, or non-finite playback positions to `0.0`.
pub fn sanitize_position_secs(position_secs: f64) -> f64 {
    if position_secs.is_finite() && position_secs > 0.0 {
        position_secs
    } else {
        0.0
    }
}

/// Translates OS media state updates into deduplicated [`PlaybackEvent`]s pushed to a
/// [`PlaybackObserver`].
#[derive(Debug)]
pub struct MediaEventEmitter<O: PlaybackObserver> {
    observer: O,
    last_track: Option<Track>,
    last_status: PlaybackStatus,
    initialized: bool,
}

impl<O: PlaybackObserver> MediaEventEmitter<O> {
    pub fn new(observer: O) -> Self {
        Self {
            observer,
            last_track: None,
            last_status: PlaybackStatus::Unknown,
            initialized: false,
        }
    }

    pub fn observer(&self) -> &O {
        &self.observer
    }

    /// Diffs a complete [`NormalizedMediaState`] snapshot against the previous state and emits
    /// `TrackChanged`, `PlaybackStateChanged`, or `PositionUpdated` into the observer.
    pub fn apply_snapshot(&mut self, state: NormalizedMediaState, now_ns: u64) -> Vec<PlaybackEvent> {
        let pos = sanitize_position_secs(state.position_secs);
        let mut emitted = Vec::new();

        if !self.initialized || state.track != self.last_track {
            let event = PlaybackEvent::TrackChanged {
                track: state.track.clone(),
                position_secs: pos,
                now_ns,
            };
            self.last_track = state.track;
            self.observer.on_event(event.clone());
            emitted.push(event);
        }

        if !self.initialized || state.status != self.last_status {
            let event = PlaybackEvent::PlaybackStateChanged {
                status: state.status,
                position_secs: pos,
                now_ns,
            };
            self.last_status = state.status;
            self.observer.on_event(event.clone());
            emitted.push(event);
        }

        if emitted.is_empty() {
            let event = PlaybackEvent::PositionUpdated {
                position_secs: pos,
                now_ns,
            };
            self.observer.on_event(event.clone());
            emitted.push(event);
        }

        self.initialized = true;
        emitted
    }

    /// Emits a `TrackChanged` event only if the track differs from the last emitted track.
    pub fn emit_track_changed(
        &mut self,
        track: Option<Track>,
        position_secs: f64,
        now_ns: u64,
    ) -> Option<PlaybackEvent> {
        if self.initialized && track == self.last_track {
            return None;
        }
        let pos = sanitize_position_secs(position_secs);
        let event = PlaybackEvent::TrackChanged {
            track: track.clone(),
            position_secs: pos,
            now_ns,
        };
        self.last_track = track;
        self.initialized = true;
        self.observer.on_event(event.clone());
        Some(event)
    }

    /// Emits a `PlaybackStateChanged` event only if the status differs from the last emitted status.
    pub fn emit_state_changed(
        &mut self,
        status: PlaybackStatus,
        position_secs: f64,
        now_ns: u64,
    ) -> Option<PlaybackEvent> {
        if self.initialized && status == self.last_status {
            return None;
        }
        let pos = sanitize_position_secs(position_secs);
        let event = PlaybackEvent::PlaybackStateChanged {
            status,
            position_secs: pos,
            now_ns,
        };
        self.last_status = status;
        self.initialized = true;
        self.observer.on_event(event.clone());
        Some(event)
    }

    /// Always emits a `PositionUpdated` event to refresh the playback anchor (e.g., on seek).
    pub fn emit_position(&mut self, position_secs: f64, now_ns: u64) -> PlaybackEvent {
        let event = PlaybackEvent::PositionUpdated {
            position_secs: sanitize_position_secs(position_secs),
            now_ns,
        };
        self.initialized = true;
        self.observer.on_event(event.clone());
        event
    }

    /// Clears the active track and marks playback as stopped (e.g., when Spotify exits).
    pub fn clear(&mut self, now_ns: u64) -> Vec<PlaybackEvent> {
        let mut emitted = Vec::new();
        if let Some(ev) = self.emit_track_changed(None, 0.0, now_ns) {
            emitted.push(ev);
        }
        if let Some(ev) = self.emit_state_changed(PlaybackStatus::Stopped, 0.0, now_ns) {
            emitted.push(ev);
        }
        emitted
    }
}

/// Polls a [`MediaSessionAdapter`] once and forwards any state transition (or session loss)
/// into the [`MediaEventEmitter`].
pub fn poll_once<A: MediaSessionAdapter, O: PlaybackObserver>(
    adapter: &mut A,
    emitter: &mut MediaEventEmitter<O>,
    clock: &dyn MonotonicClock,
) -> Result<Vec<PlaybackEvent>, MediaError> {
    let now_ns = clock.now_ns();
    match adapter.poll_snapshot()? {
        Some(state) => Ok(emitter.apply_snapshot(state, now_ns)),
        None => Ok(emitter.clear(now_ns)),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use lyricora_core::models::PlaybackSnapshot;
    use lyricora_core::platform::CorePlaybackState;
    use lyricora_core::sync::interpolated_position;

    use super::*;

    struct FakeClock {
        now_ns: Mutex<u64>,
    }

    impl FakeClock {
        fn new(initial_ns: u64) -> Self {
            Self {
                now_ns: Mutex::new(initial_ns),
            }
        }

        fn advance_secs(&self, secs: u64) {
            *self.now_ns.lock().unwrap() += secs * 1_000_000_000;
        }
    }

    impl MonotonicClock for FakeClock {
        fn now_ns(&self) -> u64 {
            *self.now_ns.lock().unwrap()
        }
    }

    struct RecordingObserver {
        events: Arc<Mutex<Vec<PlaybackEvent>>>,
        core: CorePlaybackState,
    }

    impl RecordingObserver {
        fn new() -> Self {
            Self {
                events: Arc::new(Mutex::new(Vec::new())),
                core: CorePlaybackState::new(),
            }
        }

        fn events(&self) -> Vec<PlaybackEvent> {
            self.events.lock().unwrap().clone()
        }
    }

    impl PlaybackObserver for RecordingObserver {
        fn on_event(&self, event: PlaybackEvent) {
            self.events.lock().unwrap().push(event.clone());
            self.core.on_event(event);
        }

        fn snapshot(&self) -> PlaybackSnapshot {
            self.core.snapshot()
        }
    }

    struct MockMediaAdapter {
        queue: VecDeque<Result<Option<NormalizedMediaState>, MediaError>>,
    }

    impl MockMediaAdapter {
        fn new(items: Vec<Result<Option<NormalizedMediaState>, MediaError>>) -> Self {
            Self {
                queue: items.into(),
            }
        }
    }

    impl MediaSessionAdapter for MockMediaAdapter {
        fn source_name(&self) -> &'static str {
            "mock"
        }

        fn poll_snapshot(&mut self) -> Result<Option<NormalizedMediaState>, MediaError> {
            self.queue.pop_front().unwrap_or(Ok(None))
        }
    }

    fn sample_track(id: &str, title: &str, art: Option<&str>) -> Track {
        Track {
            id: id.into(),
            title: title.into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 200.0,
            artwork_url: art.map(Into::into),
        }
    }

    #[test]
    fn sanitize_position_clamps_invalid_values() {
        assert_eq!(sanitize_position_secs(-5.0), 0.0);
        assert_eq!(sanitize_position_secs(f64::NAN), 0.0);
        assert_eq!(sanitize_position_secs(f64::INFINITY), 0.0);
        assert_eq!(sanitize_position_secs(f64::NEG_INFINITY), 0.0);
        assert_eq!(sanitize_position_secs(0.0), 0.0);
        assert_eq!(sanitize_position_secs(42.5), 42.5);
    }

    #[test]
    fn mock_adapter_drives_full_lifecycle_into_core_state() {
        let clock = FakeClock::new(1_000_000_000);
        let observer = RecordingObserver::new();
        let mut emitter = MediaEventEmitter::new(observer);

        let track_a = sample_track("spotify:track:1", "Track A", None);
        let track_a_with_art = sample_track("spotify:track:1", "Track A", Some("https://img/a.jpg"));
        let track_b = sample_track("spotify:track:2", "Track B", Some("https://img/b.jpg"));

        let mut adapter = MockMediaAdapter::new(vec![
            // 1. Initial playing snapshot emits TrackChanged + PlaybackStateChanged
            Ok(Some(NormalizedMediaState {
                track: Some(track_a.clone()),
                status: PlaybackStatus::Playing,
                position_secs: 12.0,
            })),
            // 2. Same track & status emits only PositionUpdated (seek/refresh)
            Ok(Some(NormalizedMediaState {
                track: Some(track_a.clone()),
                status: PlaybackStatus::Playing,
                position_secs: 30.0,
            })),
            // 3. Artwork URL resolved for same track ID emits TrackChanged only
            Ok(Some(NormalizedMediaState {
                track: Some(track_a_with_art.clone()),
                status: PlaybackStatus::Playing,
                position_secs: 32.0,
            })),
            // 4. Pause emits PlaybackStateChanged only
            Ok(Some(NormalizedMediaState {
                track: Some(track_a_with_art.clone()),
                status: PlaybackStatus::Paused,
                position_secs: 35.0,
            })),
            // 5. Next track playing emits TrackChanged + PlaybackStateChanged
            Ok(Some(NormalizedMediaState {
                track: Some(track_b.clone()),
                status: PlaybackStatus::Playing,
                position_secs: 0.0,
            })),
            // 6. Player exited emits TrackChanged(None) + PlaybackStateChanged(Stopped)
            Ok(None),
            // 7. Subsequent empty polls are deduplicated (no events)
            Ok(None),
        ]);

        let e1 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(e1.len(), 2);
        assert!(matches!(e1[0], PlaybackEvent::TrackChanged { .. }));
        assert!(matches!(
            e1[1],
            PlaybackEvent::PlaybackStateChanged {
                status: PlaybackStatus::Playing,
                ..
            }
        ));
        assert!((interpolated_position(&emitter.observer().snapshot(), clock.now_ns() + 3_000_000_000) - 15.0).abs() < 1e-6);

        clock.advance_secs(5);
        let e2 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(
            e2,
            vec![PlaybackEvent::PositionUpdated {
                position_secs: 30.0,
                now_ns: 6_000_000_000,
            }]
        );

        clock.advance_secs(2);
        let e3 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(e3.len(), 1);
        assert!(matches!(e3[0], PlaybackEvent::TrackChanged { .. }));
        assert_eq!(
            emitter.observer().snapshot().track.as_ref().and_then(|t| t.artwork_url.as_deref()),
            Some("https://img/a.jpg")
        );

        clock.advance_secs(3);
        let e4 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(
            e4,
            vec![PlaybackEvent::PlaybackStateChanged {
                status: PlaybackStatus::Paused,
                position_secs: 35.0,
                now_ns: 11_000_000_000,
            }]
        );

        clock.advance_secs(1);
        let e5 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(e5.len(), 2);
        assert_eq!(emitter.observer().snapshot().track, Some(track_b));
        assert_eq!(emitter.observer().snapshot().status, PlaybackStatus::Playing);

        clock.advance_secs(10);
        let e6 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert_eq!(e6.len(), 2);
        assert!(emitter.observer().snapshot().track.is_none());
        assert_eq!(emitter.observer().snapshot().status, PlaybackStatus::Stopped);

        clock.advance_secs(1);
        let e7 = poll_once(&mut adapter, &mut emitter, &clock).unwrap();
        assert!(e7.is_empty());

        // Total events recorded: 2 + 1 + 1 + 1 + 2 + 2 = 9
        assert_eq!(emitter.observer().events().len(), 9);
    }

    #[test]
    fn incremental_emitters_suppress_duplicates_and_always_emit_seek() {
        let mut emitter = MediaEventEmitter::new(CorePlaybackState::new());
        let track = sample_track("t1", "Song", None);

        assert!(emitter.emit_track_changed(Some(track.clone()), 5.0, 100).is_some());
        assert!(emitter.emit_track_changed(Some(track.clone()), 6.0, 200).is_none());

        assert!(emitter.emit_state_changed(PlaybackStatus::Playing, 6.0, 300).is_some());
        assert!(emitter.emit_state_changed(PlaybackStatus::Playing, 7.0, 400).is_none());

        let seek = emitter.emit_position(45.0, 500);
        assert_eq!(
            seek,
            PlaybackEvent::PositionUpdated {
                position_secs: 45.0,
                now_ns: 500,
            }
        );
        assert_eq!(emitter.observer().snapshot().anchor_position_secs, 45.0);
    }

    #[test]
    fn poll_once_propagates_adapter_error_without_clearing_state() {
        let clock = FakeClock::new(100);
        let mut emitter = MediaEventEmitter::new(CorePlaybackState::new());
        let track = sample_track("t1", "Song", None);
        emitter.emit_track_changed(Some(track.clone()), 10.0, 100);

        let mut adapter = MockMediaAdapter::new(vec![Err(MediaError::Connection {
            message: "session bus lost".into(),
        })]);

        let err = poll_once(&mut adapter, &mut emitter, &clock).unwrap_err();
        assert_eq!(
            err,
            MediaError::Connection {
                message: "session bus lost".into(),
            }
        );
        assert_eq!(emitter.observer().snapshot().track, Some(track));
    }

    #[test]
    fn system_monotonic_clock_is_non_decreasing() {
        let clock = SystemMonotonicClock::new();
        let t1 = clock.now_ns();
        let t2 = clock.now_ns();
        assert!(t2 >= t1);
    }
}
