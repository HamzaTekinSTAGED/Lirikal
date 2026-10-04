use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as WindowsPlaybackStatus,
};

use crate::{
    models::{PlaybackSnapshot, PlaybackSource, PlaybackStatus},
    state::unix_millis,
};

pub fn read_snapshot() -> Option<PlaybackSnapshot> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .ok()?
        .get()
        .ok()?;
    let session = manager.GetCurrentSession().ok()?;
    let app_id = session
        .SourceAppUserModelId()
        .ok()?
        .to_string_lossy()
        .to_lowercase();
    let source = if app_id.contains("spotify") {
        PlaybackSource::Spotify
    } else if app_id.contains("chrome")
        || app_id.contains("firefox")
        || app_id.contains("msedge")
        || app_id.contains("brave")
    {
        PlaybackSource::Youtube
    } else {
        return None;
    };

    let properties = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let timeline = session.GetTimelineProperties().ok()?;
    let playback = session.GetPlaybackInfo().ok()?;
    let title = properties
        .Title()
        .ok()?
        .to_string_lossy()
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }
    let state = match playback.PlaybackStatus().ok()? {
        WindowsPlaybackStatus::Playing => PlaybackStatus::Playing,
        WindowsPlaybackStatus::Paused => PlaybackStatus::Paused,
        _ => PlaybackStatus::Stopped,
    };
    let playback_rate = playback
        .PlaybackRate()
        .ok()
        .and_then(|reference| reference.Value().ok())
        .unwrap_or(1.0);
    let position_ms = timeline.Position().ok()?.Duration.max(0) as u64 / 10_000;
    let duration_ms = timeline.EndTime().ok()?.Duration.max(0) as u64 / 10_000;
    let artist = properties
        .Artist()
        .ok()
        .map(|value| value.to_string_lossy())
        .filter(|value| !value.is_empty());
    let album = properties
        .AlbumTitle()
        .ok()
        .map(|value| value.to_string_lossy())
        .filter(|value| !value.is_empty());

    Some(PlaybackSnapshot {
        source,
        source_track_id: Some(app_id),
        title,
        artist,
        album,
        duration_ms,
        position_ms,
        playback_rate,
        state,
        captured_at_ms: unix_millis(),
    })
}
