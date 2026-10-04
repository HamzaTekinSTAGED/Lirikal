use std::collections::HashSet;

use regex::Regex;

use crate::models::{PlaybackSnapshot, PlaybackSource};

#[derive(Debug, Clone)]
pub struct TrackQuery {
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_ms: u64,
}

pub fn clean_title(input: &str) -> String {
    let suffix = Regex::new(
        r"(?i)\s*[\(\[][^\)\]]*(official\s*(music\s*)?(video|audio)|lyrics?|lyric\s*video|visuali[sz]er|4k|hd)[^\)\]]*[\)\]]\s*$",
    )
    .expect("valid suffix regex");
    let youtube = Regex::new(r"(?i)\s+-\s+youtube\s*$").expect("valid youtube regex");
    let mut value = youtube.replace(input.trim(), "").to_string();
    loop {
        let next = suffix.replace(value.trim(), "").trim().to_string();
        if next == value {
            break;
        }
        value = next;
    }
    value
        .trim_matches(|character: char| character == '-' || character.is_whitespace())
        .trim()
        .to_string()
}

pub fn track_query(snapshot: &PlaybackSnapshot) -> TrackQuery {
    let cleaned = clean_title(&snapshot.title);
    let mut title = cleaned.clone();
    let mut artist = snapshot.artist.clone().map(|value| {
        value
            .trim_end_matches(" - Topic")
            .trim_end_matches(" – Topic")
            .to_string()
    });

    if snapshot.source == PlaybackSource::Youtube {
        if let Some((left, right)) = cleaned.split_once(" - ") {
            if !left.trim().is_empty() && !right.trim().is_empty() {
                artist = Some(left.trim().to_string());
                title = right.trim().to_string();
            }
        }
    }

    TrackQuery {
        title,
        artist,
        album: snapshot.album.clone(),
        duration_ms: snapshot.duration_ms,
    }
}

pub fn normalize(input: &str) -> String {
    input
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn token_similarity(left: &str, right: &str) -> f64 {
    let left: HashSet<_> = normalize(left)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let right: HashSet<_> = normalize(right)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let intersection = left.intersection(&right).count() as f64;
    let union = left.union(&right).count() as f64;
    intersection / union
}

pub fn match_score(
    query: &TrackQuery,
    candidate_title: &str,
    candidate_artist: &str,
    candidate_duration_seconds: Option<f64>,
) -> f64 {
    let title = token_similarity(&query.title, candidate_title);
    let artist = query
        .artist
        .as_deref()
        .map(|value| token_similarity(value, candidate_artist))
        .unwrap_or(0.5);
    let duration = candidate_duration_seconds
        .filter(|value| *value > 0.0 && query.duration_ms > 0)
        .map(|value| {
            let delta = (value * 1000.0 - query.duration_ms as f64).abs();
            (1.0 - delta / 15_000.0).clamp(0.0, 1.0)
        })
        .unwrap_or(0.5);
    title * 0.58 + artist * 0.27 + duration * 0.15
}

pub fn track_key(query: &TrackQuery) -> String {
    format!(
        "{}|{}|{}",
        normalize(&query.title),
        normalize(query.artist.as_deref().unwrap_or_default()),
        query.duration_ms / 2_000
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{PlaybackSource, PlaybackStatus};

    fn youtube(title: &str) -> PlaybackSnapshot {
        PlaybackSnapshot {
            source: PlaybackSource::Youtube,
            source_track_id: None,
            title: title.into(),
            artist: Some("Channel".into()),
            album: None,
            duration_ms: 201_000,
            position_ms: 0,
            playback_rate: 1.0,
            state: PlaybackStatus::Playing,
            captured_at_ms: 0,
        }
    }

    #[test]
    fn cleans_and_splits_youtube_titles() {
        let query = track_query(&youtube("Massive Attack - Teardrop (Official Video)"));
        assert_eq!(query.artist.as_deref(), Some("Massive Attack"));
        assert_eq!(query.title, "Teardrop");
    }

    #[test]
    fn ranks_close_metadata_above_wrong_tracks() {
        let query = track_query(&youtube("Massive Attack - Teardrop"));
        let good = match_score(&query, "Teardrop", "Massive Attack", Some(201.0));
        let bad = match_score(&query, "Angel", "Massive Attack", Some(380.0));
        assert!(good > 0.95);
        assert!(bad < 0.5);
    }
}
