use reqwest::{Client, StatusCode};
use serde::Deserialize;
use thiserror::Error;

use crate::{
    lrc::{parse_lrc, parse_plain},
    matching::{match_score, TrackQuery},
    models::{LyricsDocument, LyricsKind},
};

const BASE_URL: &str = "https://lrclib.net/api";
const MINIMUM_MATCH_SCORE: f64 = 0.64;

#[derive(Debug, Error)]
pub enum LyricsError {
    #[error("the lyrics provider is unreachable")]
    Offline,
    #[error("the lyrics provider returned an error")]
    Provider,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrclibTrack {
    id: i64,
    track_name: String,
    artist_name: String,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    plain_lyrics: Option<String>,
    #[serde(default)]
    synced_lyrics: Option<String>,
}

#[derive(Clone)]
pub struct LrclibClient {
    client: Client,
}

impl LrclibClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("MusicLir/0.1.0 (personal desktop lyrics overlay)")
            .timeout(std::time::Duration::from_secs(8))
            .build()
            .expect("valid LRCLIB client");
        Self { client }
    }

    pub async fn resolve(&self, query: &TrackQuery) -> Result<Option<LyricsDocument>, LyricsError> {
        if let Some(track) = self.exact(query).await? {
            return Ok(to_document(track));
        }
        let mut candidates = self.search(query).await?;
        candidates.sort_by(|left, right| {
            let left_score = match_score(query, &left.track_name, &left.artist_name, left.duration);
            let right_score =
                match_score(query, &right.track_name, &right.artist_name, right.duration);
            right_score.total_cmp(&left_score)
        });
        let Some(best) = candidates.into_iter().next() else {
            return Ok(None);
        };
        if match_score(query, &best.track_name, &best.artist_name, best.duration)
            < MINIMUM_MATCH_SCORE
        {
            return Ok(None);
        }
        Ok(to_document(best))
    }

    async fn exact(&self, query: &TrackQuery) -> Result<Option<LrclibTrack>, LyricsError> {
        let mut parameters = vec![
            ("track_name", query.title.clone()),
            ("duration", (query.duration_ms / 1_000).to_string()),
        ];
        if let Some(artist) = &query.artist {
            parameters.push(("artist_name", artist.clone()));
        }
        if let Some(album) = &query.album {
            parameters.push(("album_name", album.clone()));
        }
        let response = self
            .client
            .get(format!("{BASE_URL}/get"))
            .query(&parameters)
            .send()
            .await
            .map_err(classify_error)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(LyricsError::Provider);
        }
        response.json().await.map(Some).map_err(classify_error)
    }

    async fn search(&self, query: &TrackQuery) -> Result<Vec<LrclibTrack>, LyricsError> {
        let search = format!(
            "{} {}",
            query.artist.as_deref().unwrap_or_default(),
            query.title
        );
        let response = self
            .client
            .get(format!("{BASE_URL}/search"))
            .query(&[("q", search.trim())])
            .send()
            .await
            .map_err(classify_error)?;
        if !response.status().is_success() {
            return Err(LyricsError::Provider);
        }
        response.json().await.map_err(classify_error)
    }
}

fn classify_error(error: reqwest::Error) -> LyricsError {
    if error.is_connect() || error.is_timeout() {
        LyricsError::Offline
    } else {
        LyricsError::Provider
    }
}

fn to_document(track: LrclibTrack) -> Option<LyricsDocument> {
    if track.instrumental {
        return Some(LyricsDocument {
            provider: "lrclib".into(),
            provider_id: track.id,
            kind: LyricsKind::Instrumental,
            lines: vec![],
        });
    }
    if let Some(synced) = track.synced_lyrics.filter(|value| !value.trim().is_empty()) {
        let lines = parse_lrc(&synced);
        if !lines.is_empty() {
            return Some(LyricsDocument {
                provider: "lrclib".into(),
                provider_id: track.id,
                kind: LyricsKind::Synced,
                lines,
            });
        }
    }
    track
        .plain_lyrics
        .filter(|value| !value.trim().is_empty())
        .map(|plain| LyricsDocument {
            provider: "lrclib".into(),
            provider_id: track.id,
            kind: LyricsKind::Plain,
            lines: parse_plain(&plain),
        })
}
