use std::{collections::HashMap, path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::models::LyricsDocument;

const MAX_ENTRIES: usize = 500;
const SUCCESS_TTL_MS: u64 = 180 * 24 * 60 * 60 * 1_000;
const MISS_TTL_MS: u64 = 24 * 60 * 60 * 1_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CacheEntry {
    document: Option<LyricsDocument>,
    expires_at_ms: u64,
    last_used_at_ms: u64,
}

#[derive(Clone)]
pub struct LyricsCache {
    path: PathBuf,
    entries: Arc<Mutex<HashMap<String, CacheEntry>>>,
}

impl LyricsCache {
    pub async fn load(path: PathBuf) -> Self {
        let entries = tokio::fs::read(&path)
            .await
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            path,
            entries: Arc::new(Mutex::new(entries)),
        }
    }

    pub async fn get(&self, key: &str, now_ms: u64) -> Option<Option<LyricsDocument>> {
        let mut entries = self.entries.lock().await;
        let entry = entries.get_mut(key)?;
        if entry.expires_at_ms <= now_ms {
            entries.remove(key);
            return None;
        }
        entry.last_used_at_ms = now_ms;
        Some(entry.document.clone())
    }

    pub async fn put(&self, key: String, document: Option<LyricsDocument>, now_ms: u64) {
        let ttl = if document.is_some() {
            SUCCESS_TTL_MS
        } else {
            MISS_TTL_MS
        };
        let mut entries = self.entries.lock().await;
        entries.insert(
            key,
            CacheEntry {
                document,
                expires_at_ms: now_ms + ttl,
                last_used_at_ms: now_ms,
            },
        );
        if entries.len() > MAX_ENTRIES {
            if let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used_at_ms)
                .map(|(key, _)| key.clone())
            {
                entries.remove(&oldest);
            }
        }
        let snapshot = entries.clone();
        drop(entries);
        self.persist(&snapshot).await;
    }

    async fn persist(&self, entries: &HashMap<String, CacheEntry>) {
        let Some(parent) = self.path.parent() else {
            return;
        };
        if tokio::fs::create_dir_all(parent).await.is_err() {
            return;
        }
        let Ok(bytes) = serde_json::to_vec(entries) else {
            return;
        };
        let temporary = self.path.with_extension("json.tmp");
        if tokio::fs::write(&temporary, bytes).await.is_ok() {
            let _ = tokio::fs::rename(temporary, &self.path).await;
        }
    }
}
