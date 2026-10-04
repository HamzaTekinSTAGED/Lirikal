use std::{sync::Arc, time::Duration};

use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::{
    models::{PlaybackSnapshot, PlaybackStatus},
    state::{AppCore, CandidateOrigin},
};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

pub fn spawn_monitor(app: AppHandle, core: Arc<AppCore>) {
    let (sender, mut receiver) = mpsc::channel::<Option<PlaybackSnapshot>>(2);
    spawn_source(sender);

    tauri::async_runtime::spawn(async move {
        let mut last_sent: Option<PlaybackSnapshot> = None;
        let mut last_emit = std::time::Instant::now() - Duration::from_secs(10);
        while let Some(next) = receiver.recv().await {
            match next {
                Some(snapshot) => {
                    let should_emit = should_emit_snapshot(last_sent.as_ref(), &snapshot)
                        || last_emit.elapsed() >= Duration::from_secs(5);
                    let changed = core.ingest(CandidateOrigin::System, snapshot).await;
                    if changed || should_emit {
                        last_emit = std::time::Instant::now();
                        let _ = app.emit("desktop-state", core.view().await);
                    }
                    if changed {
                        let core = core.clone();
                        let app = app.clone();
                        tauri::async_runtime::spawn(async move {
                            core.resolve_active().await;
                            let _ = app.emit("desktop-state", core.view().await);
                        });
                    }
                    last_sent = core.view().await.playback;
                }
                None => {
                    core.clear_system_candidate().await;
                    if last_sent.take().is_some() {
                        last_emit = std::time::Instant::now();
                        let _ = app.emit("desktop-state", core.view().await);
                    }
                }
            }
        }
    });
}

#[cfg(target_os = "linux")]
fn spawn_source(sender: mpsc::Sender<Option<PlaybackSnapshot>>) {
    // PlayerFinder contains an Rc-backed D-Bus connection. Keep it on one blocking thread and
    // reuse it instead of opening a new session-bus connection on every poll.
    tauri::async_runtime::spawn_blocking(move || {
        let monitor = linux::MprisMonitor::new();
        loop {
            let snapshot = monitor.as_ref().and_then(|value| value.read_snapshot());
            if sender.blocking_send(snapshot).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}

#[cfg(target_os = "windows")]
fn spawn_source(sender: mpsc::Sender<Option<PlaybackSnapshot>>) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            let snapshot = tokio::task::spawn_blocking(windows::read_snapshot)
                .await
                .ok()
                .flatten();
            if sender.send(snapshot).await.is_err() {
                break;
            }
        }
    });
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn spawn_source(sender: mpsc::Sender<Option<PlaybackSnapshot>>) {
    drop(sender);
}

fn should_emit_snapshot(previous: Option<&PlaybackSnapshot>, next: &PlaybackSnapshot) -> bool {
    let Some(previous) = previous else {
        return true;
    };
    if previous.source != next.source
        || previous.source_track_id != next.source_track_id
        || previous.title != next.title
        || previous.artist != next.artist
        || previous.album != next.album
        || previous.duration_ms != next.duration_ms
        || previous.state != next.state
        || (previous.playback_rate - next.playback_rate).abs() > 0.01
    {
        return true;
    }

    let elapsed_ms = next.captured_at_ms.saturating_sub(previous.captured_at_ms);
    let expected = if previous.state == PlaybackStatus::Playing {
        previous
            .position_ms
            .saturating_add((elapsed_ms as f64 * previous.playback_rate) as u64)
    } else {
        previous.position_ms
    };
    expected.abs_diff(next.position_ms) > 750
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PlaybackSource;

    fn snapshot(position_ms: u64, captured_at_ms: u64) -> PlaybackSnapshot {
        PlaybackSnapshot {
            source: PlaybackSource::Spotify,
            source_track_id: Some("track:1".into()),
            title: "Track".into(),
            artist: Some("Artist".into()),
            album: None,
            duration_ms: 180_000,
            position_ms,
            playback_rate: 1.0,
            state: PlaybackStatus::Playing,
            captured_at_ms,
        }
    }

    #[test]
    fn ignores_expected_position_progress() {
        assert!(!should_emit_snapshot(
            Some(&snapshot(10_000, 1_000)),
            &snapshot(11_000, 2_000)
        ));
    }

    #[test]
    fn emits_after_seek() {
        assert!(should_emit_snapshot(
            Some(&snapshot(10_000, 1_000)),
            &snapshot(45_000, 2_000)
        ));
    }
}
