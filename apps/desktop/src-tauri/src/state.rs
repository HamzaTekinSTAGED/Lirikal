use std::{path::PathBuf, sync::Arc, time::Instant};

use tokio::sync::RwLock;

use crate::{
    cache::LyricsCache,
    lrclib::{LrclibClient, LyricsError},
    matching::{track_key, track_query},
    models::{
        AppSettings, DesktopState, LyricsDocument, LyricsStatus, PlaybackSnapshot, PlaybackStatus,
    },
    settings,
};

#[derive(Debug, Clone, Copy)]
pub enum CandidateOrigin {
    Browser,
    System,
}

#[derive(Debug, Clone)]
struct Candidate {
    snapshot: PlaybackSnapshot,
    received_at: Instant,
}

#[derive(Debug)]
struct RuntimeState {
    browser: Option<Candidate>,
    system: Option<Candidate>,
    active: Option<PlaybackSnapshot>,
    active_track_key: Option<String>,
    lyrics: Option<LyricsDocument>,
    lyrics_status: LyricsStatus,
    status_message: String,
    browser_connections: usize,
    overlay_visible: bool,
}

pub struct AppCore {
    runtime: RwLock<RuntimeState>,
    settings: RwLock<AppSettings>,
    settings_path: PathBuf,
    cache: LyricsCache,
    provider: LrclibClient,
}

impl AppCore {
    pub async fn new(data_dir: PathBuf) -> Arc<Self> {
        let settings_path = data_dir.join("settings.json");
        let loaded_settings = settings::validate(settings::load(&settings_path));
        let cache = LyricsCache::load(data_dir.join("lyrics-cache.json")).await;
        Arc::new(Self {
            runtime: RwLock::new(RuntimeState {
                browser: None,
                system: None,
                active: None,
                active_track_key: None,
                lyrics: None,
                lyrics_status: LyricsStatus::Idle,
                status_message: "Play something on Spotify or YouTube.".into(),
                browser_connections: 0,
                overlay_visible: false,
            }),
            settings: RwLock::new(loaded_settings),
            settings_path,
            cache,
            provider: LrclibClient::new(),
        })
    }

    pub async fn view(&self) -> DesktopState {
        let runtime = self.runtime.read().await;
        let settings = self.settings.read().await;
        DesktopState {
            playback: runtime.active.clone(),
            lyrics: runtime.lyrics.clone(),
            lyrics_status: runtime.lyrics_status.clone(),
            status_message: runtime.status_message.clone(),
            browser_connected: runtime.browser_connections > 0,
            overlay_visible: runtime.overlay_visible,
            settings: settings.clone(),
        }
    }

    pub async fn settings(&self) -> AppSettings {
        self.settings.read().await.clone()
    }

    pub async fn update_settings(&self, next: AppSettings) -> std::io::Result<()> {
        let next = settings::validate(next);
        settings::save(&self.settings_path, &next)?;
        *self.settings.write().await = next;
        Ok(())
    }

    pub async fn rotate_pairing_token(&self) -> std::io::Result<()> {
        let mut next = self.settings.read().await.clone();
        next.pairing_token = settings::new_pairing_token();
        self.update_settings(next).await
    }

    pub async fn set_overlay_visible(&self, visible: bool) {
        self.runtime.write().await.overlay_visible = visible;
    }

    pub async fn set_browser_connected(&self, connected: bool) {
        let mut runtime = self.runtime.write().await;
        if connected {
            runtime.browser_connections = runtime.browser_connections.saturating_add(1);
        } else {
            runtime.browser_connections = runtime.browser_connections.saturating_sub(1);
        }
    }

    pub async fn ingest(&self, origin: CandidateOrigin, snapshot: PlaybackSnapshot) -> bool {
        if !snapshot.validate() {
            return false;
        }
        let mut runtime = self.runtime.write().await;
        let candidate = Candidate {
            snapshot,
            received_at: Instant::now(),
        };
        match origin {
            CandidateOrigin::Browser => runtime.browser = Some(candidate),
            CandidateOrigin::System => runtime.system = Some(candidate),
        }

        let selected = select_candidate(&runtime).map(|value| value.snapshot.clone());
        let selected_key = selected
            .as_ref()
            .map(|value| track_key(&track_query(value)));
        let changed = selected_key != runtime.active_track_key;
        runtime.active = selected;
        if changed {
            runtime.active_track_key = selected_key;
            runtime.lyrics = None;
            if runtime.active.is_some() {
                runtime.lyrics_status = LyricsStatus::Loading;
                runtime.status_message = "Finding synchronized lyrics…".into();
            } else {
                runtime.lyrics_status = LyricsStatus::Idle;
                runtime.status_message = "Play something on Spotify or YouTube.".into();
            }
        }
        changed
    }

    pub async fn clear_system_candidate(&self) {
        let mut runtime = self.runtime.write().await;
        runtime.system = None;
        let selected = select_candidate(&runtime).map(|value| value.snapshot.clone());
        if selected.is_none() {
            runtime.active = None;
            runtime.active_track_key = None;
            runtime.lyrics = None;
            runtime.lyrics_status = LyricsStatus::Idle;
            runtime.status_message = "Play something on Spotify or YouTube.".into();
        }
    }

    pub async fn resolve_active(&self) {
        let (snapshot, expected_key) = {
            let runtime = self.runtime.read().await;
            let Some(snapshot) = runtime.active.clone() else {
                return;
            };
            let Some(key) = runtime.active_track_key.clone() else {
                return;
            };
            (snapshot, key)
        };
        let query = track_query(&snapshot);
        let now = unix_millis();
        if let Some(cached) = self.cache.get(&expected_key, now).await {
            self.apply_resolution(&expected_key, cached, None).await;
            return;
        }

        match self.provider.resolve(&query).await {
            Ok(document) => {
                self.cache
                    .put(expected_key.clone(), document.clone(), now)
                    .await;
                self.apply_resolution(&expected_key, document, None).await;
            }
            Err(error) => {
                self.apply_resolution(&expected_key, None, Some(error))
                    .await
            }
        }
    }

    async fn apply_resolution(
        &self,
        expected_key: &str,
        document: Option<LyricsDocument>,
        error: Option<LyricsError>,
    ) {
        let mut runtime = self.runtime.write().await;
        if runtime.active_track_key.as_deref() != Some(expected_key) {
            return;
        }
        runtime.lyrics = document;
        let resolved_kind = runtime
            .lyrics
            .as_ref()
            .map(|document| document.kind.clone());
        match (resolved_kind, error) {
            (Some(kind), _) => {
                runtime.lyrics_status = LyricsStatus::Ready;
                runtime.status_message = match kind {
                    crate::models::LyricsKind::Synced => "Synchronized lyrics".into(),
                    crate::models::LyricsKind::Plain => "Plain lyrics — timing unavailable".into(),
                    crate::models::LyricsKind::Instrumental => "Instrumental track".into(),
                };
            }
            (None, Some(LyricsError::Offline)) => {
                runtime.lyrics_status = LyricsStatus::OfflineMiss;
                runtime.status_message = "Offline, and this track is not cached.".into();
            }
            (None, Some(LyricsError::Provider)) => {
                runtime.lyrics_status = LyricsStatus::ProviderError;
                runtime.status_message = "The lyrics service is temporarily unavailable.".into();
            }
            (None, None) => {
                runtime.lyrics_status = LyricsStatus::NoMatch;
                runtime.status_message = "No reliable lyrics match was found.".into();
            }
        }
    }
}

fn select_candidate(runtime: &RuntimeState) -> Option<&Candidate> {
    let now = Instant::now();
    let browser = runtime.browser.as_ref().filter(|candidate| {
        let age = now.saturating_duration_since(candidate.received_at);
        age.as_secs_f32()
            < if candidate.snapshot.state == PlaybackStatus::Playing {
                2.0
            } else {
                15.0
            }
    });
    if browser.is_some() {
        return browser;
    }
    runtime.system.as_ref().filter(|candidate| {
        now.saturating_duration_since(candidate.received_at)
            .as_secs_f32()
            < 3.0
    })
}

pub fn unix_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
