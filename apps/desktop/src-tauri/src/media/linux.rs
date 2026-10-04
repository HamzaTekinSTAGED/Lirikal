use mpris::{PlaybackStatus as MprisStatus, PlayerFinder};

use crate::{
    models::{PlaybackSnapshot, PlaybackSource, PlaybackStatus},
    state::unix_millis,
};

pub struct MprisMonitor {
    finder: PlayerFinder,
}

impl MprisMonitor {
    pub fn new() -> Option<Self> {
        let mut finder = PlayerFinder::new().ok()?;
        // A stalled media client should not block the monitor thread for several seconds.
        finder.set_player_timeout_ms(400);
        Some(Self { finder })
    }

    pub fn read_snapshot(&self) -> Option<PlaybackSnapshot> {
        read_snapshot(&self.finder)
    }
}

fn read_snapshot(finder: &PlayerFinder) -> Option<PlaybackSnapshot> {
    let player = finder.find_active().ok()?;
    let identity = player.identity().to_lowercase();
    let metadata = player.get_metadata().ok()?;
    let url = metadata.url().unwrap_or_default().to_lowercase();
    let source = if identity.contains("spotify") {
        PlaybackSource::Spotify
    } else if (identity.contains("chrome")
        || identity.contains("chromium")
        || identity.contains("firefox")
        || identity.contains("brave"))
        && (url.contains("youtube.com") || url.contains("youtu.be"))
    {
        PlaybackSource::Youtube
    } else {
        return None;
    };

    let title = metadata.title()?.trim().to_string();
    if title.is_empty() {
        return None;
    }
    let state = match player.get_playback_status().ok()? {
        MprisStatus::Playing => PlaybackStatus::Playing,
        MprisStatus::Paused => PlaybackStatus::Paused,
        MprisStatus::Stopped => PlaybackStatus::Stopped,
    };
    let artists = metadata
        .artists()
        .map(|values| values.join(", "))
        .filter(|value| !value.is_empty());

    Some(PlaybackSnapshot {
        source,
        source_track_id: metadata.url().map(str::to_string),
        title,
        artist: artists,
        album: metadata.album_name().map(str::to_string),
        duration_ms: metadata
            .length()
            .map(|value| value.as_millis() as u64)
            .unwrap_or_default(),
        position_ms: player
            .get_position()
            .map(|value| value.as_millis() as u64)
            .unwrap_or_default(),
        playback_rate: player.get_playback_rate().unwrap_or(1.0),
        state,
        captured_at_ms: unix_millis(),
    })
}
