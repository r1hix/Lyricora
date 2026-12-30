use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use regex::Regex;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use tokio::sync::{broadcast, watch, Mutex};

use crate::cache::LyricsCache;
use crate::lrc::{parse_lrc_str, parse_plain_lyrics};
use crate::models::{CoreError, LyricsPayload, Track};

pub const DEFAULT_LRCLIB_BASE_URL: &str = "https://lrclib.net";
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
pub const DEFAULT_MAX_RETRIES: usize = 2;
pub const DEFAULT_RETRY_BACKOFF: Duration = Duration::from_millis(250);

pub fn default_user_agent() -> String {
    format!("Lyricora/{}", env!("CARGO_PKG_VERSION"))
}

fn paren_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\([^)]*\)").expect("valid paren regex"))
}

fn bracket_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[[^\]]*\]").expect("valid bracket regex"))
}

fn clean_title_for_search(title: &str) -> String {
    let no_parens = paren_regex().replace_all(title, "");
    let no_brackets = bracket_regex().replace_all(&no_parens, "");
    no_brackets
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug, Clone)]
pub struct LyricsClientConfig {
    pub base_url: String,
    pub user_agent: String,
    pub timeout: Duration,
    pub max_retries: usize,
    pub retry_backoff: Duration,
}

impl Default for LyricsClientConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_LRCLIB_BASE_URL.to_string(),
            user_agent: default_user_agent(),
            timeout: DEFAULT_REQUEST_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
            retry_backoff: DEFAULT_RETRY_BACKOFF,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrclibResponse {
    instrumental: Option<bool>,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

struct ActiveRequest {
    key: String,
    cancel_tx: watch::Sender<bool>,
}

/// LRCLIB lyrics client with disk/memory caching, request de-duplication, and track-change cancellation.
pub struct LyricsClient {
    http: Client,
    config: LyricsClientConfig,
    cache: Arc<LyricsCache>,
    in_flight: Mutex<HashMap<String, broadcast::Sender<Result<LyricsPayload, CoreError>>>>,
    active: Mutex<Option<ActiveRequest>>,
}

impl LyricsClient {
    pub fn new(config: LyricsClientConfig, cache: Arc<LyricsCache>) -> Result<Self, CoreError> {
        let http = Client::builder()
            .timeout(config.timeout)
            .user_agent(&config.user_agent)
            .build()
            .map_err(|e| CoreError::Network {
                message: e.to_string(),
            })?;

        Ok(Self {
            http,
            config,
            cache,
            in_flight: Mutex::new(HashMap::new()),
            active: Mutex::new(None),
        })
    }

    /// Cancels any currently running fetch (e.g., when switching tracks or shutting down).
    pub async fn cancel_active(&self) {
        if let Some(prev) = self.active.lock().await.take() {
            let _ = prev.cancel_tx.send(true);
        }
    }

    /// Fetches lyrics for `track`, checking cache first, de-duplicating concurrent requests for the
    /// same cache key, and cancelling any in-flight request for a different track.
    pub async fn fetch_lyrics(
        &self,
        track: &Track,
        now_unix_secs: u64,
    ) -> Result<LyricsPayload, CoreError> {
        let key = track.cache_key();

        if let Some(cached) = self.cache.get(&key, now_unix_secs) {
            return Ok(cached);
        }

        // Cancel any active fetch for a different track key; subscribe if same key is in flight.
        let (leader, rx, cancel_rx) = {
            let mut active_guard = self.active.lock().await;
            let mut in_flight_guard = self.in_flight.lock().await;

            if let Some(tx) = in_flight_guard.get(&key) {
                (false, Some(tx.subscribe()), None)
            } else {
                if let Some(prev) = active_guard.take() {
                    if prev.key != key {
                        let _ = prev.cancel_tx.send(true);
                    }
                }
                let (cancel_tx, cancel_rx) = watch::channel(false);
                *active_guard = Some(ActiveRequest {
                    key: key.clone(),
                    cancel_tx,
                });
                let (tx, _) = broadcast::channel(4);
                in_flight_guard.insert(key.clone(), tx);
                (true, None, Some(cancel_rx))
            }
        };

        if !leader {
            let mut sub = rx.expect("subscriber channel exists");
            return match sub.recv().await {
                Ok(res) => res,
                Err(_) => Err(CoreError::Cancelled),
            };
        }

        let mut cancel_rx = cancel_rx.expect("leader cancel channel exists");
        let fetch_result = tokio::select! {
            res = self.fetch_from_lrclib(track) => res,
            _ = wait_for_cancel(&mut cancel_rx) => Err(CoreError::Cancelled),
        };

        // Only cache positive or confirmed not-found results; never cache transient network/cancel errors.
        if let Ok(ref payload) = fetch_result {
            self.cache.insert(&key, payload.clone(), now_unix_secs);
        }

        // Notify any de-duplicated waiters and clear state.
        let tx = self.in_flight.lock().await.remove(&key);
        {
            let mut active_guard = self.active.lock().await;
            if active_guard.as_ref().is_some_and(|a| a.key == key) {
                active_guard.take();
            }
        }
        if let Some(tx) = tx {
            let _ = tx.send(fetch_result.clone());
        }

        fetch_result
    }

    async fn fetch_from_lrclib(&self, track: &Track) -> Result<LyricsPayload, CoreError> {
        let mut saw_transient_error = None;

        match self.fetch_exact(track).await {
            Ok(Some(payload)) => return Ok(payload),
            Ok(None) => {}
            Err(err) => saw_transient_error = Some(err),
        }

        match self.fetch_search(track).await {
            Ok(Some(payload)) => return Ok(payload),
            Ok(None) => {}
            Err(err) => saw_transient_error = Some(err),
        }

        if let Some(err) = saw_transient_error {
            Err(err)
        } else {
            Ok(LyricsPayload::empty())
        }
    }

    async fn fetch_exact(&self, track: &Track) -> Result<Option<LyricsPayload>, CoreError> {
        let url = format!("{}/api/get", self.config.base_url.trim_end_matches('/'));
        let duration = (track.duration.round() as i64).to_string();
        let params = [
            ("artist_name", track.artist.as_str()),
            ("track_name", track.title.as_str()),
            ("album_name", track.album.as_str()),
            ("duration", duration.as_str()),
        ];

        let Some(body) = self.get_with_retry(&url, &params).await? else {
            return Ok(None);
        };

        let decoded: LrclibResponse =
            serde_json::from_str(&body).map_err(|e| CoreError::InvalidResponse {
                message: e.to_string(),
            })?;

        let payload = parse_lrclib_response(&decoded, track.duration);
        if payload.is_positive() || payload.plain_lyrics.is_some() {
            Ok(Some(payload))
        } else {
            Ok(None)
        }
    }

    async fn fetch_search(&self, track: &Track) -> Result<Option<LyricsPayload>, CoreError> {
        let url = format!("{}/api/search", self.config.base_url.trim_end_matches('/'));
        let clean_title = clean_title_for_search(&track.title);
        let params = [
            ("track_name", clean_title.as_str()),
            ("artist_name", track.artist.as_str()),
        ];

        let Some(body) = self.get_with_retry(&url, &params).await? else {
            return Ok(None);
        };

        let decoded: Vec<LrclibResponse> =
            serde_json::from_str(&body).map_err(|e| CoreError::InvalidResponse {
                message: e.to_string(),
            })?;

        let best = decoded
            .iter()
            .find(|item| {
                item.synced_lyrics
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty())
                    || item.instrumental == Some(true)
            })
            .or_else(|| decoded.first());

        Ok(best.map(|item| parse_lrclib_response(item, track.duration)))
    }

    /// Executes GET with max retries and exponential backoff on network errors / 5xx.
    /// Never retries on 404.
    async fn get_with_retry(
        &self,
        url: &str,
        query: &[(&str, &str)],
    ) -> Result<Option<String>, CoreError> {
        let mut attempt = 0;

        loop {
            let result = self.http.get(url).query(query).send().await;
            match result {
                Ok(resp) => {
                    let status = resp.status();
                    if status == StatusCode::NOT_FOUND {
                        return Ok(None);
                    }
                    if status.is_success() {
                        let text = resp.text().await.map_err(|e| CoreError::InvalidResponse {
                            message: e.to_string(),
                        })?;
                        return Ok(Some(text));
                    }
                    if status.is_server_error() && attempt < self.config.max_retries {
                        let delay = self.config.retry_backoff * (1u32 << attempt);
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(CoreError::Network {
                        message: format!("HTTP {status}"),
                    });
                }
                Err(err) => {
                    if attempt < self.config.max_retries {
                        let delay = self.config.retry_backoff * (1u32 << attempt);
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(CoreError::Network {
                        message: err.to_string(),
                    });
                }
            }
        }
    }
}

async fn wait_for_cancel(rx: &mut watch::Receiver<bool>) {
    while !*rx.borrow() {
        if rx.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

fn parse_lrclib_response(response: &LrclibResponse, track_duration: f64) -> LyricsPayload {
    if response.instrumental == Some(true) {
        return LyricsPayload::instrumental();
    }

    if let Some(synced) = response.synced_lyrics.as_deref() {
        if !synced.trim().is_empty() {
            let lines = parse_lrc_str(synced, track_duration);
            if !lines.is_empty() {
                return LyricsPayload {
                    lines,
                    is_instrumental: false,
                    is_synced: true,
                    plain_lyrics: response.plain_lyrics.clone(),
                };
            }
        }
    }

    if let Some(plain) = response.plain_lyrics.as_deref() {
        if !plain.trim().is_empty() {
            return parse_plain_lyrics(plain);
        }
    }

    LyricsPayload::empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn test_config(base_url: String) -> LyricsClientConfig {
        LyricsClientConfig {
            base_url,
            user_agent: "Lyricora/test".into(),
            timeout: Duration::from_secs(2),
            max_retries: 2,
            retry_backoff: Duration::from_millis(5),
        }
    }

    fn sample_track(title: &str) -> Track {
        Track {
            id: "spotify:track:1".into(),
            title: title.into(),
            artist: "Coldplay".into(),
            album: "Parachutes".into(),
            duration: 267.0,
            artwork_url: None,
        }
    }

    #[tokio::test]
    async fn fetches_exact_synced_lyrics_and_caches_result() {
        let server = MockServer::start().await;
        let body = serde_json::json!({
            "instrumental": false,
            "plainLyrics": "Look at the stars",
            "syncedLyrics": "[00:33.80] Look at the stars\n[00:36.23] Look how they shine for you"
        });

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .and(header("user-agent", "Lyricora/test"))
            .and(query_param("artist_name", "Coldplay"))
            .and(query_param("track_name", "Yellow"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;

        let cache = Arc::new(LyricsCache::in_memory_only());
        let client = LyricsClient::new(test_config(server.uri()), cache).unwrap();
        let track = sample_track("Yellow");

        let first = client.fetch_lyrics(&track, 1000).await.unwrap();
        assert!(first.is_synced);
        assert_eq!(first.lines.len(), 2);
        assert_eq!(first.lines[0].raw_text, "Look at the stars");

        // Second call served from cache without hitting server
        let second = client.fetch_lyrics(&track, 1005).await.unwrap();
        assert_eq!(first, second);
    }

    #[tokio::test]
    async fn does_not_retry_on_404_and_falls_back_to_search_with_cleaned_title() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;

        let search_body = serde_json::json!([
            {
                "instrumental": false,
                "plainLyrics": "Plain only",
                "syncedLyrics": null
            },
            {
                "instrumental": false,
                "plainLyrics": "Look at the stars",
                "syncedLyrics": "[00:10.00] Look at the stars"
            }
        ]);

        Mock::given(method("GET"))
            .and(path("/api/search"))
            .and(query_param("track_name", "Yellow"))
            .and(query_param("artist_name", "Coldplay"))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_body))
            .expect(1)
            .mount(&server)
            .await;

        let client =
            LyricsClient::new(test_config(server.uri()), Arc::new(LyricsCache::in_memory_only()))
                .unwrap();
        let track = sample_track("Yellow (Remastered 2020) [Live]");
        let payload = client.fetch_lyrics(&track, 2000).await.unwrap();
        assert!(payload.is_synced);
        assert_eq!(payload.lines[0].raw_text, "Look at the stars");
    }

    #[tokio::test]
    async fn returns_plain_lyrics_as_unsynced_when_no_synced_available() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "instrumental": false,
                "plainLyrics": "Line one\nLine two",
                "syncedLyrics": null
            })))
            .mount(&server)
            .await;

        let client =
            LyricsClient::new(test_config(server.uri()), Arc::new(LyricsCache::in_memory_only()))
                .unwrap();
        let payload = client
            .fetch_lyrics(&sample_track("Plain"), 1000)
            .await
            .unwrap();
        assert!(!payload.is_synced);
        assert_eq!(payload.lines.len(), 2);
    }

    #[tokio::test]
    async fn retries_on_5xx_then_succeeds() {
        let server = MockServer::start().await;
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_clone = attempts.clone();

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .respond_with(move |_req: &wiremock::Request| {
                let n = attempts_clone.fetch_add(1, Ordering::SeqCst);
                if n < 2 {
                    ResponseTemplate::new(503)
                } else {
                    ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "instrumental": true,
                        "plainLyrics": null,
                        "syncedLyrics": null
                    }))
                }
            })
            .expect(3)
            .mount(&server)
            .await;

        let client =
            LyricsClient::new(test_config(server.uri()), Arc::new(LyricsCache::in_memory_only()))
                .unwrap();
        let payload = client
            .fetch_lyrics(&sample_track("Ambient"), 1000)
            .await
            .unwrap();
        assert!(payload.is_instrumental);
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn deduplicates_concurrent_requests_for_same_key() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(80))
                    .set_body_json(serde_json::json!({
                        "instrumental": false,
                        "syncedLyrics": "[00:01.00] Together"
                    })),
            )
            .expect(1)
            .mount(&server)
            .await;

        let client = Arc::new(
            LyricsClient::new(test_config(server.uri()), Arc::new(LyricsCache::in_memory_only()))
                .unwrap(),
        );
        let t1 = sample_track("Dedup");
        let t2 = sample_track("Dedup");
        let c1 = client.clone();
        let c2 = client.clone();

        let (r1, r2) = tokio::join!(
            tokio::spawn(async move { c1.fetch_lyrics(&t1, 1000).await }),
            tokio::spawn(async move { c2.fetch_lyrics(&t2, 1000).await })
        );

        let p1 = r1.unwrap().unwrap();
        let p2 = r2.unwrap().unwrap();
        assert_eq!(p1, p2);
        assert_eq!(p1.lines[0].raw_text, "Together");
    }

    #[tokio::test]
    async fn track_change_cancels_previous_inflight_fetch() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .and(query_param("track_name", "Slow"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_millis(300))
                    .set_body_json(serde_json::json!({
                        "syncedLyrics": "[00:01.00] Too late"
                    })),
            )
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .and(query_param("track_name", "Fast"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "syncedLyrics": "[00:01.00] Right now"
            })))
            .mount(&server)
            .await;

        let client = Arc::new(
            LyricsClient::new(test_config(server.uri()), Arc::new(LyricsCache::in_memory_only()))
                .unwrap(),
        );

        let slow = sample_track("Slow");
        let fast = sample_track("Fast");
        let c1 = client.clone();
        let slow_task = tokio::spawn(async move { c1.fetch_lyrics(&slow, 1000).await });

        tokio::time::sleep(Duration::from_millis(40)).await;
        let fast_res = client.fetch_lyrics(&fast, 1000).await.unwrap();
        assert_eq!(fast_res.lines[0].raw_text, "Right now");

        let slow_res = slow_task.await.unwrap();
        assert_eq!(slow_res, Err(CoreError::Cancelled));
    }

    #[tokio::test]
    async fn does_not_cache_transient_errors() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/get"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/search"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let cache = Arc::new(LyricsCache::in_memory_only());
        let client = LyricsClient::new(test_config(server.uri()), cache.clone()).unwrap();
        let track = sample_track("ErrorSong");

        let res = client.fetch_lyrics(&track, 1000).await;
        assert!(matches!(res, Err(CoreError::Network { .. })));
        assert_eq!(cache.get(&track.cache_key(), 1000), None);
    }
}
