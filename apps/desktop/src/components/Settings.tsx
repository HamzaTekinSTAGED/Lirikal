import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AppSettings, DesktopState } from "../types";

interface Props {
  state: DesktopState;
  onChange: (state: DesktopState) => void;
}

export function Settings({ state, onChange }: Props) {
  const [draft, setDraft] = useState<AppSettings>(state.settings);
  const [saved, setSaved] = useState(false);

  useEffect(() => setDraft(state.settings), [state.settings]);

  function update<K extends keyof AppSettings>(key: K, value: AppSettings[K]): void {
    setDraft((current) => ({ ...current, [key]: value }));
    setSaved(false);
  }

  async function save(): Promise<void> {
    const next = await invoke<DesktopState>("update_settings", {
      settings: { ...draft, onboardingComplete: true },
    });
    onChange(next);
    setSaved(true);
  }

  async function rotateToken(): Promise<void> {
    const next = await invoke<DesktopState>("rotate_pairing_token");
    onChange(next);
    setDraft(next.settings);
  }

  return (
    <main className="settings-shell">
      <section className="settings-hero">
        <div>
          <p className="eyebrow">MUSIC LIR</p>
          <h1>Your music, one line at a time.</h1>
          <p>The app stays in your tray until you call the lyric overlay.</p>
        </div>
        <div className={`connection ${state.browserConnected ? "online" : ""}`}>
          <span />{state.browserConnected ? "Browser connected" : "Browser disconnected"}
        </div>
      </section>

      <section className="settings-card">
        <h2>Browser pairing</h2>
        <p>Paste these values into the Chrome or Firefox helper extension.</p>
        <label>Endpoint<input readOnly value={draft.bridgeEndpoint} /></label>
        <label>Pairing token<div className="inline-field"><input readOnly value={draft.pairingToken} /><button onClick={() => void navigator.clipboard.writeText(draft.pairingToken)}>Copy</button></div></label>
        <button className="text-button" type="button" onClick={() => void rotateToken()}>Rotate pairing token</button>
      </section>

      <section className="settings-grid">
        <div className="settings-card">
          <h2>Shortcuts</h2>
          <label>Show or hide<input value={draft.overlayShortcut} onChange={(event) => update("overlayShortcut", event.target.value)} /></label>
          <label>Lock or unlock<input value={draft.lockShortcut} onChange={(event) => update("lockShortcut", event.target.value)} /></label>
        </div>
        <div className="settings-card">
          <h2>Appearance</h2>
          <label>Font size <output>{draft.fontSize}px</output><input type="range" min="18" max="42" value={draft.fontSize} onChange={(event) => update("fontSize", Number(event.target.value))} /></label>
          <label>Opacity <output>{Math.round(draft.opacity * 100)}%</output><input type="range" min="0.45" max="1" step="0.05" value={draft.opacity} onChange={(event) => update("opacity", Number(event.target.value))} /></label>
        </div>
      </section>

      <section className="settings-card check-row">
        <div><h2>Launch in the background</h2><p>Start Music Lir after you sign in.</p></div>
        <input type="checkbox" checked={draft.autostart} onChange={(event) => update("autostart", event.target.checked)} />
      </section>

      <footer className="settings-actions">
        <span>{saved ? "Settings saved" : "Changes stay local to this computer."}</span>
        <button className="primary-button" type="button" onClick={() => void save()}>Save settings</button>
      </footer>
    </main>
  );
}
