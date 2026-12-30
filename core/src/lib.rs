pub mod artwork;
pub mod cache;
pub mod lrc;
pub mod lyrics;
pub mod models;
pub mod platform;
pub mod sync;

use std::path::PathBuf;
use std::sync::Arc;

use tokio::runtime::{Builder, Runtime};
use tokio::sync::oneshot;

use crate::artwork::{ArtworkClient, ArtworkClientConfig};
use crate::cache::LyricsCache;
use crate::lyrics::{LyricsClient, LyricsClientConfig};
pub use crate::models::{
    CoreError, LyricLine, LyricWord, LyricsPayload, PlaybackEvent, PlaybackSnapshot,
    PlaybackStatus, SurroundingLines, Track,
};
pub use crate::platform::{CorePlaybackState, PlaybackObserver};

uniffi::setup_scaffolding!();

/// Main UniFFI-exported facade owning a private Tokio runtime, playback state, lyrics client,
/// persistent cache, and artwork fallback lookup client.
#[derive(uniffi::Object)]
pub struct LyricoraCore {
    runtime: Runtime,
    playback: Arc<CorePlaybackState>,
    lyrics: Arc<LyricsClient>,
    artwork: Arc<ArtworkClient>,
}

#[uniffi::export]
impl LyricoraCore {
    #[uniffi::constructor]
    pub fn new(cache_dir: String) -> Result<Self, CoreError> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("lyricora-core")
            .enable_all()
            .build()
            .map_err(|e| CoreError::Runtime {
                message: e.to_string(),
            })?;

        let dir = if cache_dir.trim().is_empty() {
            None
        } else {
            Some(PathBuf::from(cache_dir))
        };

        let cache = Arc::new(LyricsCache::new(dir));
        let lyrics = Arc::new(LyricsClient::new(LyricsClientConfig::default(), cache)?);
        let artwork = Arc::new(ArtworkClient::new(ArtworkClientConfig::default())?);

        Ok(Self {
            runtime,
            playback: Arc::new(CorePlaybackState::new()),
            lyrics,
            artwork,
        })
    }

    pub fn on_playback_event(&self, event: PlaybackEvent) {
        self.playback.on_event(event);
    }

    pub fn playback_snapshot(&self) -> PlaybackSnapshot {
        self.playback.snapshot()
    }

    pub fn cancel_active_fetch(&self) {
        let lyrics = self.lyrics.clone();
        self.runtime.block_on(async move {
            lyrics.cancel_active().await;
        });
    }

    pub fn fetch_lyrics_blocking(
        &self,
        track: Track,
        now_unix_secs: u64,
    ) -> Result<LyricsPayload, CoreError> {
        let lyrics = self.lyrics.clone();
        self.runtime
            .block_on(async move { lyrics.fetch_lyrics(&track, now_unix_secs).await })
    }

    pub async fn fetch_lyrics_async(
        &self,
        track: Track,
        now_unix_secs: u64,
    ) -> Result<LyricsPayload, CoreError> {
        let lyrics = self.lyrics.clone();
        let (tx, rx) = oneshot::channel();
        self.runtime.spawn(async move {
            let res = lyrics.fetch_lyrics(&track, now_unix_secs).await;
            let _ = tx.send(res);
        });
        rx.await.map_err(|_| CoreError::Cancelled)?
    }

    pub fn fetch_artwork_url_blocking(&self, track: Track) -> Result<Option<String>, CoreError> {
        let artwork = self.artwork.clone();
        self.runtime
            .block_on(async move { artwork.resolve_artwork_url(&track).await })
    }

    pub async fn fetch_artwork_url_async(&self, track: Track) -> Result<Option<String>, CoreError> {
        let artwork = self.artwork.clone();
        let (tx, rx) = oneshot::channel();
        self.runtime.spawn(async move {
            let res = artwork.resolve_artwork_url(&track).await;
            let _ = tx.send(res);
        });
        rx.await.map_err(|_| CoreError::Cancelled)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_facade_handles_playback_events_without_host_runtime() {
        let core = LyricoraCore::new("".into()).unwrap();
        let track = Track {
            id: "t1".into(),
            title: "Test".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 120.0,
            artwork_url: Some("https://example.com/art.jpg".into()),
        };

        core.on_playback_event(PlaybackEvent::TrackChanged {
            track: Some(track.clone()),
            position_secs: 10.0,
            now_ns: 1_000_000_000,
        });
        core.on_playback_event(PlaybackEvent::PlaybackStateChanged {
            status: PlaybackStatus::Playing,
            position_secs: 10.0,
            now_ns: 1_000_000_000,
        });

        let snap = core.playback_snapshot();
        assert_eq!(snap.track.as_ref(), Some(&track));
        assert!((sync::interpolated_position(&snap, 3_000_000_000) - 12.0).abs() < 1e-6);

        // Player-provided artwork URL resolves locally with zero network calls
        assert_eq!(
            core.fetch_artwork_url_blocking(track).unwrap(),
            Some("https://example.com/art.jpg".into())
        );

        core.cancel_active_fetch();
    }
}
