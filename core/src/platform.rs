use std::sync::Mutex;

use crate::models::{PlaybackEvent, PlaybackSnapshot};

/// Host/OS media adapters push normalized playback events into types implementing this trait.
pub trait PlaybackObserver: Send + Sync {
    fn on_event(&self, event: PlaybackEvent);
    fn snapshot(&self) -> PlaybackSnapshot;
}

/// Default thread-safe playback state machine calibrated solely from host-supplied timestamps.
#[derive(Debug, Default)]
pub struct CorePlaybackState {
    snapshot: Mutex<PlaybackSnapshot>,
}

impl CorePlaybackState {
    pub fn new() -> Self {
        Self::default()
    }
}

impl PlaybackObserver for CorePlaybackState {
    fn on_event(&self, event: PlaybackEvent) {
        let mut snap = self
            .snapshot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        match event {
            PlaybackEvent::TrackChanged {
                track,
                position_secs,
                now_ns,
            } => {
                snap.track_duration_secs = track.as_ref().map(|t| t.duration).unwrap_or(0.0);
                snap.track = track;
                snap.anchor_position_secs = position_secs.max(0.0);
                snap.anchor_time_ns = now_ns;
            }
            PlaybackEvent::PlaybackStateChanged {
                status,
                position_secs,
                now_ns,
            } => {
                snap.status = status;
                snap.anchor_position_secs = position_secs.max(0.0);
                snap.anchor_time_ns = now_ns;
            }
            PlaybackEvent::PositionUpdated {
                position_secs,
                now_ns,
            } => {
                snap.anchor_position_secs = position_secs.max(0.0);
                snap.anchor_time_ns = now_ns;
            }
        }
    }

    fn snapshot(&self) -> PlaybackSnapshot {
        self.snapshot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PlaybackStatus, Track};
    use crate::sync::interpolated_position;

    #[test]
    fn processes_track_state_and_position_events() {
        let state = CorePlaybackState::new();
        let track = Track {
            id: "spotify:track:1".into(),
            title: "Song".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 180.0,
            artwork_url: None,
        };

        state.on_event(PlaybackEvent::TrackChanged {
            track: Some(track.clone()),
            position_secs: 0.0,
            now_ns: 1_000_000_000,
        });
        state.on_event(PlaybackEvent::PlaybackStateChanged {
            status: PlaybackStatus::Playing,
            position_secs: 5.0,
            now_ns: 2_000_000_000,
        });

        let snap = state.snapshot();
        assert_eq!(snap.track, Some(track));
        assert_eq!(snap.status, PlaybackStatus::Playing);
        assert!((snap.track_duration_secs - 180.0).abs() < 1e-6);
        assert!((interpolated_position(&snap, 5_000_000_000) - 8.0).abs() < 1e-6);

        state.on_event(PlaybackEvent::PositionUpdated {
            position_secs: 42.0,
            now_ns: 6_000_000_000,
        });
        assert!((state.snapshot().anchor_position_secs - 42.0).abs() < 1e-6);

        state.on_event(PlaybackEvent::TrackChanged {
            track: None,
            position_secs: -3.0,
            now_ns: 7_000_000_000,
        });
        let cleared = state.snapshot();
        assert!(cleared.track.is_none());
        assert_eq!(cleared.track_duration_secs, 0.0);
        assert_eq!(cleared.anchor_position_secs, 0.0);
    }
}
