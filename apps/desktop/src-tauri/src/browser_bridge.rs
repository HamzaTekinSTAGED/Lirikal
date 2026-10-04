use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    extract::{
        ws::{Message, WebSocket},
        State, WebSocketUpgrade,
    },
    response::IntoResponse,
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use tauri::{AppHandle, Emitter, Manager};

use crate::{
    models::{BrowserClientMessage, BrowserStatusMessage, PlaybackSource},
    state::{AppCore, CandidateOrigin},
};

const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_MESSAGES_PER_SECOND: u32 = 20;

#[derive(Clone)]
struct BridgeState {
    core: Arc<AppCore>,
    app: AppHandle,
}

pub fn spawn(app: AppHandle, core: Arc<AppCore>) {
    tauri::async_runtime::spawn(async move {
        let state = BridgeState { core, app };
        let router = Router::new()
            .route("/health", get(|| async { "Music Lir" }))
            .route("/ws", get(upgrade))
            .with_state(state);
        let Ok(listener) = tokio::net::TcpListener::bind("127.0.0.1:48731").await else {
            tracing::error!("could not bind browser bridge to 127.0.0.1:48731");
            return;
        };
        if let Err(error) = axum::serve(listener, router).await {
            tracing::error!(%error, "browser bridge stopped");
        }
    });
}

async fn upgrade(ws: WebSocketUpgrade, State(state): State<BridgeState>) -> impl IntoResponse {
    ws.max_message_size(MAX_MESSAGE_BYTES)
        .on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: BridgeState) {
    let Ok(Some(Ok(Message::Text(first)))) =
        tokio::time::timeout(Duration::from_secs(5), socket.next()).await
    else {
        let _ = socket.close().await;
        return;
    };
    if first.len() > MAX_MESSAGE_BYTES {
        let _ = socket.close().await;
        return;
    }
    let Ok(BrowserClientMessage::Hello {
        version: 1,
        token,
        client_id,
        extension_version,
    }) = serde_json::from_str(&first)
    else {
        let _ = socket.close().await;
        return;
    };
    let expected = state.core.settings().await.pairing_token;
    if token != expected || client_id.len() > 100 || extension_version.len() > 50 {
        let _ = socket.close().await;
        return;
    }

    state.core.set_browser_connected(true).await;
    emit_state(&state).await;
    let status = BrowserStatusMessage {
        version: 1,
        kind: "status",
        connected: true,
        message: "Connected",
    };
    if let Ok(payload) = serde_json::to_string(&status) {
        let _ = socket.send(Message::Text(payload.into())).await;
    }

    let mut window_started = Instant::now();
    let mut messages = 0u32;
    while let Some(Ok(message)) = socket.next().await {
        let Message::Text(payload) = message else {
            continue;
        };
        if payload.len() > MAX_MESSAGE_BYTES {
            break;
        }
        if window_started.elapsed() >= Duration::from_secs(1) {
            window_started = Instant::now();
            messages = 0;
        }
        messages += 1;
        if messages > MAX_MESSAGES_PER_SECOND {
            break;
        }
        let Ok(BrowserClientMessage::Snapshot {
            version: 1,
            snapshot,
        }) = serde_json::from_str(&payload)
        else {
            continue;
        };
        if !matches!(
            snapshot.source,
            PlaybackSource::Youtube | PlaybackSource::SpotifyWeb
        ) {
            continue;
        }
        let changed = state.core.ingest(CandidateOrigin::Browser, snapshot).await;
        emit_state(&state).await;
        if changed {
            let state = state.clone();
            tauri::async_runtime::spawn(async move {
                state.core.resolve_active().await;
                emit_state(&state).await;
            });
        }
    }

    state.core.set_browser_connected(false).await;
    emit_state(&state).await;
}

async fn emit_state(state: &BridgeState) {
    let view = state.core.view().await;
    if let Some(tray) = state.app.try_state::<crate::TrayState>() {
        tray.set_browser_connected(view.browser_connected);
    }
    let _ = state.app.emit("desktop-state", view);
}
