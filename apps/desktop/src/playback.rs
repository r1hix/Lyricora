use std::sync::Arc;
use std::time::Duration;

use iced::futures::{SinkExt, Stream};
use iced::Subscription;
use lyricora_core::models::{PlaybackEvent, PlaybackSnapshot, PlaybackStatus};
use lyricora_platform_media::{
    CorePlaybackState, MonotonicClock, PlaybackObserver, SystemMonotonicClock,
};
use tokio::sync::mpsc;

use crate::state::demo_track_and_lyrics;

/// `PlaybackObserver` adapter that forwards every normalized `PlaybackEvent` onto a Tokio channel
/// for consumption by the `iced` subscription loop.
#[cfg_attr(not(any(target_os = "linux", target_os = "windows")), allow(dead_code))]
struct ChannelPlaybackObserver {
    core: Arc<CorePlaybackState>,
    tx: mpsc::UnboundedSender<PlaybackEvent>,
}

impl PlaybackObserver for ChannelPlaybackObserver {
    fn on_event(&self, event: PlaybackEvent) {
        self.core.on_event(event.clone());
        let _ = self.tx.send(event);
    }

    fn snapshot(&self) -> PlaybackSnapshot {
        self.core.snapshot()
    }
}

/// Returns an `iced::Subscription` emitting normalized `PlaybackEvent`s from either the OS media
/// backend (`linux` MPRIS / `windows` SMTC) or the built-in `--demo` playback loop.
pub fn playback_subscription(demo_mode: bool) -> Subscription<PlaybackEvent> {
    if demo_mode {
        Subscription::run(demo_playback_stream)
    } else {
        Subscription::run(live_playback_stream)
    }
}

fn demo_playback_stream() -> impl Stream<Item = PlaybackEvent> {
    iced::stream::channel(16, async move |mut output| {
        let clock = SystemMonotonicClock::new();
        let (track, _) = demo_track_and_lyrics();
        let loop_duration = Duration::from_secs_f64(track.duration);

        let now = clock.now_ns();
        let _ = output
            .send(PlaybackEvent::TrackChanged {
                track: Some(track),
                position_secs: 0.0,
                now_ns: now,
            })
            .await;
        let _ = output
            .send(PlaybackEvent::PlaybackStateChanged {
                status: PlaybackStatus::Playing,
                position_secs: 0.0,
                now_ns: now,
            })
            .await;

        loop {
            tokio::time::sleep(loop_duration).await;
            let loop_now = clock.now_ns();
            let _ = output
                .send(PlaybackEvent::PositionUpdated {
                    position_secs: 0.0,
                    now_ns: loop_now,
                })
                .await;
        }
    })
}

fn live_playback_stream() -> impl Stream<Item = PlaybackEvent> {
    iced::stream::channel(64, async move |mut output| {
        #[cfg(target_os = "linux")]
        {
            use lyricora_platform_media::linux::MprisSpotifyObserver;
            use tokio::sync::watch;

            let (tx, mut rx) = mpsc::unbounded_channel();
            let observer = ChannelPlaybackObserver {
                core: Arc::new(CorePlaybackState::new()),
                tx,
            };
            let (_shutdown_tx, shutdown_rx) = watch::channel(false);

            tokio::spawn(async move {
                let mpris = MprisSpotifyObserver::default();
                if let Err(err) = mpris.run(observer, shutdown_rx).await {
                    eprintln!("[lyricora-desktop] Linux MPRIS observer exited: {err}");
                }
            });

            while let Some(event) = rx.recv().await {
                if output.send(event).await.is_err() {
                    break;
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            use lyricora_platform_media::windows::SmtcSpotifyObserver;

            let (tx, mut rx) = mpsc::unbounded_channel();
            let observer = ChannelPlaybackObserver {
                core: Arc::new(CorePlaybackState::new()),
                tx,
            };
            let (_shutdown_tx, shutdown_rx) = std::sync::mpsc::channel();

            std::thread::Builder::new()
                .name("lyricora-smtc".to_string())
                .spawn(move || {
                    let smtc = SmtcSpotifyObserver::default();
                    if let Err(err) = smtc.run(observer, shutdown_rx) {
                        eprintln!("[lyricora-desktop] Windows SMTC observer exited: {err}");
                    }
                })
                .ok();

            while let Some(event) = rx.recv().await {
                if output.send(event).await.is_err() {
                    break;
                }
            }
        }

        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = &mut output;
            eprintln!(
                "[lyricora-desktop] Native Rust media backend is Windows/Linux only (macOS uses Swift SpotifyObserver). Run with --demo to preview Mini HUD."
            );
            std::future::pending::<()>().await;
        }
    })
}
