use tauri::AppHandle;
#[cfg(target_os = "linux")]
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::models::AppSettings;
#[cfg(target_os = "linux")]
use crate::state::AppCore;

pub fn is_wayland_session() -> bool {
    cfg!(target_os = "linux")
        && std::env::var("XDG_SESSION_TYPE")
            .map(|value| value.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false)
}

pub fn register(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    if is_wayland_session() {
        return Ok(());
    }
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| error.to_string())?;
    app.global_shortcut()
        .on_shortcut(settings.overlay_shortcut.as_str(), |app, _, event| {
            if event.state == ShortcutState::Pressed {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { super::toggle_overlay(&app).await });
            }
        })
        .map_err(|error| error.to_string())?;
    app.global_shortcut()
        .on_shortcut(settings.lock_shortcut.as_str(), |app, _, event| {
            if event.state == ShortcutState::Pressed {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { super::toggle_lock(&app).await });
            }
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn spawn_wayland_portal(app: AppHandle) {
    if !is_wayland_session() {
        return;
    }
    tauri::async_runtime::spawn(async move {
        if let Err(error) = portal_loop(app.clone()).await {
            tracing::warn!(%error, "Wayland shortcut portal unavailable; tray controls remain available");
            let core = app.state::<std::sync::Arc<AppCore>>().inner().clone();
            let mut view = core.view().await;
            view.status_message =
                "Wayland shortcut permission was not granted; use the tray controls.".into();
            let _ = app.emit("desktop-state", view);
        }
    });
}

#[cfg(not(target_os = "linux"))]
pub fn spawn_wayland_portal(_app: AppHandle) {}

#[cfg(target_os = "linux")]
async fn portal_loop(app: AppHandle) -> anyhow::Result<()> {
    use ashpd::desktop::{
        global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut},
        CreateSessionOptions,
    };
    use futures_util::StreamExt;

    let portal = GlobalShortcuts::new().await?;
    let session = portal
        .create_session(CreateSessionOptions::default())
        .await?;
    let shortcuts = [
        NewShortcut::new("toggle-overlay", "Show or hide lyrics").preferred_trigger("CTRL+ALT+l"),
        NewShortcut::new("toggle-lock", "Lock or unlock the lyric overlay")
            .preferred_trigger("CTRL+ALT+SHIFT+l"),
    ];
    portal
        .bind_shortcuts(&session, &shortcuts, None, BindShortcutsOptions::default())
        .await?
        .response()?;
    let mut activated = portal.receive_activated().await?;
    while let Some(event) = activated.next().await {
        match event.shortcut_id() {
            "toggle-overlay" => super::toggle_overlay(&app).await,
            "toggle-lock" => super::toggle_lock(&app).await,
            _ => {}
        }
    }
    Ok(())
}
