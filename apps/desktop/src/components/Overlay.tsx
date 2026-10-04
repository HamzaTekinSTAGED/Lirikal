import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useState } from "react";
import { estimatedPosition, fiveLineWindow } from "../lib/lyrics";
import type { DesktopState } from "../types";

interface Props { state: DesktopState }

function EmptyState({ state }: Props) {
  const title = state.playback?.title ?? "Nothing playing";
  return (
    <div className="empty-state">
      <span className="source-pill">{state.playback?.source.replace("_", " ") ?? "Music Lir"}</span>
      <strong>{title}</strong>
      <span>{state.statusMessage}</span>
    </div>
  );
}

export function Overlay({ state }: Props) {
  const [now, setNow] = useState(Date.now());
  const shouldTick =
    state.overlayVisible &&
    state.playback?.state === "playing" &&
    state.lyrics?.kind === "synced";

  useEffect(() => {
    if (!shouldTick) {
      setNow(Date.now());
      return;
    }
    // KDE/WebKit can report an always-on-top or click-through overlay as document-hidden even
    // while it is plainly visible. The backend's overlayVisible flag is the reliable lifecycle
    // signal; keep the local clock moving so short lyric lines are not skipped between snapshots.
    const frame = window.setInterval(() => setNow(Date.now()), 100);
    return () => clearInterval(frame);
  }, [shouldTick]);

  const position = state.playback ? estimatedPosition(state.playback, now) : 0;
  const lines = useMemo(
    () => (state.lyrics ? fiveLineWindow(state.lyrics, position) : []),
    [state.lyrics, position],
  );
  const locked = state.settings.overlayLocked;
  const style = {
    "--overlay-opacity": String(state.settings.opacity),
    "--lyric-font-size": `${state.settings.fontSize}px`,
  } as React.CSSProperties;

  return (
    <main className={`overlay ${locked ? "is-locked" : "is-unlocked"}`} style={style}>
      {!locked && (
        <header className="overlay-toolbar" data-tauri-drag-region>
          <span data-tauri-drag-region>{state.playback?.title ?? "Music Lir"}</span>
          <button type="button" onClick={() => void invoke("toggle_overlay_lock")} title="Enable click-through">
            Lock
          </button>
        </header>
      )}
      <section className="lyrics-stage" data-tauri-drag-region={!locked || undefined}>
        {state.lyrics?.kind === "synced" && lines.length > 0 ? (
          lines.map((line) => (
            <div
              className={`lyric-line distance-${Math.abs(line.distance)} ${line.active ? "active" : ""} ${line.placeholder ? "placeholder" : ""}`}
              key={line.key}
            >
              {line.text || "\u00a0"}
            </div>
          ))
        ) : state.lyrics?.kind === "plain" ? (
          <div className="plain-lyrics" aria-label="Unsynchronized lyrics">
            {state.lyrics.lines.map((line, index) => <p key={`${index}:${line.text}`}>{line.text || "\u00a0"}</p>)}
          </div>
        ) : state.lyrics?.kind === "instrumental" ? (
          <div className="instrumental">Instrumental</div>
        ) : (
          <EmptyState state={state} />
        )}
      </section>
    </main>
  );
}
