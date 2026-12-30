use std::time::Duration;

use reqwest::Client;
use serde::Deserialize;

use crate::lyrics::{default_user_agent, DEFAULT_REQUEST_TIMEOUT};
use crate::models::{CoreError, Track};

pub const DEFAULT_ITUNES_BASE_URL: &str = "https://itunes.apple.com";

#[derive(Debug, Clone)]
pub struct ArtworkClientConfig {
    pub base_url: String,
    pub user_agent: String,
    pub timeout: Duration,
}

impl Default for ArtworkClientConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_ITUNES_BASE_URL.to_string(),
            user_agent: default_user_agent(),
            timeout: DEFAULT_REQUEST_TIMEOUT,
        }
    }
}

#[derive(Debug, Deserialize)]
struct ITunesResponse {
    results: Vec<ITunesItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ITunesItem {
    artwork_url100: Option<String>,
}

/// Shared artwork lookup client using the iTunes Search API as fallback when a player provides no URL.
pub struct ArtworkClient {
    http: Client,
    config: ArtworkClientConfig,
}

impl ArtworkClient {
    pub fn new(config: ArtworkClientConfig) -> Result<Self, CoreError> {
        let http = Client::builder()
            .timeout(config.timeout)
            .user_agent(&config.user_agent)
            .build()
            .map_err(|e| CoreError::Network {
                message: e.to_string(),
            })?;
        Ok(Self { http, config })
    }

    /// Returns the track's existing artwork URL if non-empty, otherwise queries iTunes Search API.
    pub async fn resolve_artwork_url(&self, track: &Track) -> Result<Option<String>, CoreError> {
        if let Some(url) = track.artwork_url.as_deref() {
            let trimmed = url.trim();
            if !trimmed.is_empty() {
                return Ok(Some(trimmed.to_string()));
            }
        }
        self.fetch_itunes_artwork(&track.artist, &track.title).await
    }

    pub async fn fetch_itunes_artwork(
        &self,
        artist: &str,
        title: &str,
    ) -> Result<Option<String>, CoreError> {
        let url = format!("{}/search", self.config.base_url.trim_end_matches('/'));
        let term = format!("{artist} {title}");
        let resp = self
            .http
            .get(&url)
            .query(&[("term", term.as_str()), ("entity", "song"), ("limit", "1")])
            .send()
            .await
            .map_err(|e| CoreError::Network {
                message: e.to_string(),
            })?;

        if !resp.status().is_success() {
            return Err(CoreError::Network {
                message: format!("HTTP {}", resp.status()),
            });
        }

        let decoded: ITunesResponse =
            resp.json().await.map_err(|e| CoreError::InvalidResponse {
                message: e.to_string(),
            })?;

        Ok(decoded
            .results
            .into_iter()
            .find_map(|item| item.artwork_url100)
            .map(|u| u.replace("100x100bb.jpg", "600x600bb.jpg")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn prefers_player_provided_artwork_url() {
        let server = MockServer::start().await;
        let client = ArtworkClient::new(ArtworkClientConfig {
            base_url: server.uri(),
            ..Default::default()
        })
        .unwrap();

        let track = Track {
            id: "1".into(),
            title: "Song".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 180.0,
            artwork_url: Some("https://i.scdn.co/image/abc".into()),
        };

        assert_eq!(
            client.resolve_artwork_url(&track).await.unwrap(),
            Some("https://i.scdn.co/image/abc".into())
        );
    }

    #[tokio::test]
    async fn falls_back_to_itunes_and_upscales_resolution() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .and(query_param("term", "Coldplay Yellow"))
            .and(query_param("entity", "song"))
            .and(query_param("limit", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "results": [
                    { "artworkUrl100": "https://is1-ssl.mzstatic.com/image/thumb/100x100bb.jpg" }
                ]
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = ArtworkClient::new(ArtworkClientConfig {
            base_url: server.uri(),
            ..Default::default()
        })
        .unwrap();

        let track = Track {
            id: "2".into(),
            title: "Yellow".into(),
            artist: "Coldplay".into(),
            album: "Parachutes".into(),
            duration: 267.0,
            artwork_url: None,
        };

        assert_eq!(
            client.resolve_artwork_url(&track).await.unwrap(),
            Some("https://is1-ssl.mzstatic.com/image/thumb/600x600bb.jpg".into())
        );
    }

    #[tokio::test]
    async fn returns_none_when_itunes_returns_empty_results() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "results": []
            })))
            .mount(&server)
            .await;

        let client = ArtworkClient::new(ArtworkClientConfig {
            base_url: server.uri(),
            ..Default::default()
        })
        .unwrap();

        assert_eq!(
            client.fetch_itunes_artwork("Unknown", "Track").await.unwrap(),
            None
        );
    }
}
