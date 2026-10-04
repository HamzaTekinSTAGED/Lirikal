use std::{fs, path::Path};

use rand::RngCore;

use crate::models::AppSettings;

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            overlay_shortcut: "Ctrl+Alt+L".into(),
            lock_shortcut: "Ctrl+Alt+Shift+L".into(),
            opacity: 0.86,
            font_size: 25,
            autostart: false,
            overlay_locked: false,
            onboarding_complete: false,
            pairing_token: new_pairing_token(),
            bridge_endpoint: "ws://127.0.0.1:48731/ws".into(),
        }
    }
}

pub fn load(path: &Path) -> AppSettings {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(path: &Path, settings: &AppSettings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(temporary, path)
}

pub fn validate(mut settings: AppSettings) -> AppSettings {
    settings.opacity = settings.opacity.clamp(0.45, 1.0);
    settings.font_size = settings.font_size.clamp(18, 42);
    if settings.overlay_shortcut.trim().is_empty() {
        settings.overlay_shortcut = "Ctrl+Alt+L".into();
    }
    if settings.lock_shortcut.trim().is_empty() {
        settings.lock_shortcut = "Ctrl+Alt+Shift+L".into();
    }
    settings.bridge_endpoint = "ws://127.0.0.1:48731/ws".into();
    settings
}

pub fn new_pairing_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
