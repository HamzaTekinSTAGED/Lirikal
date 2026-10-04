mod browser_bridge;
mod cache;
mod lrc;
mod lrclib;
mod matching;
mod media;
mod models;
mod settings;
mod shortcuts;
mod state;

use std::sync::Arc;

use models::{AppSettings, DesktopState};
use state::AppCore;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_window_state::StateFlags;

pub(crate) struct TrayState {
    browser_status: MenuItem<tauri::Wry>,
}

impl TrayState {
    pub(crate) fn set_browser_connected(&self, connected: bool) {
        let _ = self.browser_status.set_text(if connected {
            "Browser: connected"
        } else {
            "Browser: disconnected"
        });
    }
}

#[tauri::command]
async fn get_desktop_state(core: State<'_, Arc<AppCore>>) -> Result<DesktopState, String> {
    Ok(core.view().await)
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    core: State<'_, Arc<AppCore>>,
    settings: AppSettings,
) -> Result<DesktopState, String> {
    core.update_settings(settings.clone())
        .await
        .map_err(|error| error.to_string())?;
    if settings.autostart {
        app.autolaunch()
            .enable()
            .map_err(|error| error.to_string())?;
    } else {
        app.autolaunch()
            .disable()
            .map_err(|error| error.to_string())?;
    }
    shortcuts::register(&app, &settings)?;
    apply_overlay_lock(&app, settings.overlay_locked)?;
    emit_state(&app).await;
    Ok(core.view().await)
}

#[tauri::command]
async fn rotate_pairing_token(
    app: AppHandle,
    core: State<'_, Arc<AppCore>>,
) -> Result<DesktopState, String> {
    core.rotate_pairing_token()
        .await
        .map_err(|error| error.to_string())?;
    emit_state(&app).await;
    Ok(core.view().await)
}

#[tauri::command]
async fn toggle_overlay_visibility(app: AppHandle) -> Result<DesktopState, String> {
    toggle_overlay(&app).await;
    Ok(app.state::<Arc<AppCore>>().view().await)
}

#[tauri::command]
async fn toggle_overlay_lock(app: AppHandle) -> Result<DesktopState, String> {
    toggle_lock(&app).await;
    Ok(app.state::<Arc<AppCore>>().view().await)
}

pub(crate) async fn toggle_overlay(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let next = !visible;
    if next {
        let _ = window.show();
        let settings = app.state::<Arc<AppCore>>().settings().await;
        if !settings.overlay_locked {
            let _ = window.set_focus();
        }
    } else {
        let _ = window.hide();
    }
    app.state::<Arc<AppCore>>().set_overlay_visible(next).await;
    emit_state(app).await;
}

pub(crate) async fn toggle_lock(app: &AppHandle) {
    let core = app.state::<Arc<AppCore>>().inner().clone();
    let mut settings = core.settings().await;
    settings.overlay_locked = !settings.overlay_locked;
    if core.update_settings(settings.clone()).await.is_ok() {
        let _ = apply_overlay_lock(app, settings.overlay_locked);
        emit_state(app).await;
    }
}

fn apply_overlay_lock(app: &AppHandle, locked: bool) -> Result<(), String> {
    let Some(window) = app.get_webview_window("main") else {
        return Err("overlay window is unavailable".into());
    };
    window
        .set_ignore_cursor_events(locked)
        .map_err(|error| error.to_string())
}

async fn emit_state(app: &AppHandle) {
    let core = app.state::<Arc<AppCore>>().inner().clone();
    let _ = app.emit("desktop-state", core.view().await);
}

fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn create_tray(app: &tauri::App) -> tauri::Result<TrayState> {
    let browser_status = MenuItem::with_id(
        app,
        "browser-status",
        "Browser: disconnected",
        false,
        None::<&str>,
    )?;
    let show = MenuItem::with_id(app, "show", "Show / hide lyrics", true, None::<&str>)?;
    let lock = MenuItem::with_id(app, "lock", "Lock / unlock overlay", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Music Lir", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&browser_status, &show, &lock, &settings, &quit])?;
    let mut builder = TrayIconBuilder::new()
        .tooltip("Music Lir")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { toggle_overlay(&app).await });
            }
            "lock" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move { toggle_lock(&app).await });
            }
            "settings" => show_settings(app),
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(TrayState { browser_status })
}

pub fn run() {
    #[cfg(target_os = "linux")]
    let fontconfig_override = configure_linux_runtime();

    let run_result = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("Music Lir")
                .args(["--background"])
                .build(),
        )
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // Visibility is runtime state, not placement state. Restoring a visible window
                // while AppCore starts as hidden pauses the local lyric clock until the next
                // toggle and makes short lines appear to be skipped.
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            get_desktop_state,
            update_settings,
            rotate_pairing_token,
            toggle_overlay_visibility,
            toggle_overlay_lock
        ])
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let core = tauri::async_runtime::block_on(AppCore::new(data_dir));
            app.manage(core.clone());
            let tray_state = create_tray(app)?;
            app.manage(tray_state);

            let settings = tauri::async_runtime::block_on(core.settings());
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.hide();
            }
            tauri::async_runtime::block_on(core.set_overlay_visible(false));
            if let Err(error) = shortcuts::register(&app.handle(), &settings) {
                tracing::warn!(%error, "global shortcuts were not registered");
            }
            apply_overlay_lock(&app.handle(), settings.overlay_locked)
                .map_err(std::io::Error::other)?;
            browser_bridge::spawn(app.handle().clone(), core.clone());
            media::spawn_monitor(app.handle().clone(), core);
            shortcuts::spawn_wayland_portal(app.handle().clone());

            if !settings.onboarding_complete {
                show_settings(&app.handle());
            }

            if let Some(window) = app.get_webview_window("settings") {
                window.on_window_event({
                    let window = window.clone();
                    move |event| {
                        if let WindowEvent::CloseRequested { api, .. } = event {
                            api.prevent_close();
                            let _ = window.hide();
                        }
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!());

    #[cfg(target_os = "linux")]
    if let Some(path) = fontconfig_override {
        let _ = std::fs::remove_file(path);
    }

    run_result.expect("error while running Music Lir");
}

#[cfg(target_os = "linux")]
fn configure_linux_runtime() -> Option<std::path::PathBuf> {
    use std::io::Write;

    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|value| value.eq_ignore_ascii_case("wayland"))
        && std::env::var_os("GDK_BACKEND").is_none()
    {
        // KWin honors XWayland's always-on-top and click-through hints more reliably than native
        // Wayland toplevels. Shortcut registration still uses the desktop portal below.
        std::env::set_var("GDK_BACKEND", "x11");
    }

    if std::env::var_os("FONTCONFIG_FILE").is_some() {
        return None;
    }

    // WebKitGTK 2.52.6 can loop forever when a shared Fontconfig cache contains WOFF
    // placeholders without family names (WebKit bug 325185). Give only this process a small
    // overlay config that filters those invalid system-font entries. WebKit still loads web fonts
    // from CSS normally.
    let directory = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    let path = directory.join(format!("music-lir-fontconfig-{}.conf", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .ok()?;
    if file
        .write_all(include_bytes!("../fontconfig-music-lir.conf"))
        .is_err()
    {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    std::env::set_var("FONTCONFIG_FILE", &path);
    Some(path)
}
