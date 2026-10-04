use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackSource {
    Spotify,
    SpotifyWeb,
    Youtube,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSnapshot {
    pub source: PlaybackSource,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_track_id: Option<String>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub playback_rate: f64,
    pub state: PlaybackStatus,
    pub captured_at_ms: u64,
}

impl PlaybackSnapshot {
    pub fn validate(&self) -> bool {
        !self.title.trim().is_empty()
            && self.title.len() <= 500
            && self.artist.as_ref().is_none_or(|value| value.len() <= 300)
            && self.album.as_ref().is_none_or(|value| value.len() <= 300)
            && self.duration_ms <= 24 * 60 * 60 * 1000
            && self.position_ms <= self.duration_ms.saturating_add(30_000).max(30_000)
            && self.playback_rate.is_finite()
            && (0.1..=4.0).contains(&self.playback_rate)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LyricsKind {
    Synced,
    Plain,
    Instrumental,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LyricsDocument {
    pub provider: String,
    pub provider_id: i64,
    pub kind: LyricsKind,
    pub lines: Vec<LyricLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LyricsStatus {
    Idle,
    Loading,
    Ready,
    NoMatch,
    ProviderError,
    OfflineMiss,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub overlay_shortcut: String,
    pub lock_shortcut: String,
    pub opacity: f64,
    pub font_size: u32,
    pub autostart: bool,
    pub overlay_locked: bool,
    pub onboarding_complete: bool,
    pub pairing_token: String,
    pub bridge_endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playback: Option<PlaybackSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lyrics: Option<LyricsDocument>,
    pub lyrics_status: LyricsStatus,
    pub status_message: String,
    pub browser_connected: bool,
    pub overlay_visible: bool,
    pub settings: AppSettings,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BrowserClientMessage {
    Hello {
        version: u8,
        token: String,
        #[serde(rename = "clientId")]
        client_id: String,
        #[serde(rename = "extensionVersion")]
        extension_version: String,
    },
    Snapshot {
        version: u8,
        snapshot: PlaybackSnapshot,
    },
}

#[derive(Debug, Serialize)]
pub struct BrowserStatusMessage {
    pub version: u8,
    pub kind: &'static str,
    pub connected: bool,
    pub message: &'static str,
}
