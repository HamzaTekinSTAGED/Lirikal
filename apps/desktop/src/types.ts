import type { LyricsDocument, PlaybackSnapshot } from "@music-lir/protocol";

export type LyricsStatus =
  | "idle"
  | "loading"
  | "ready"
  | "no_match"
  | "provider_error"
  | "offline_miss";

export interface AppSettings {
  overlayShortcut: string;
  lockShortcut: string;
  opacity: number;
  fontSize: number;
  autostart: boolean;
  overlayLocked: boolean;
  onboardingComplete: boolean;
  pairingToken: string;
  bridgeEndpoint: string;
}

export interface DesktopState {
  playback?: PlaybackSnapshot;
  lyrics?: LyricsDocument;
  lyricsStatus: LyricsStatus;
  statusMessage: string;
  browserConnected: boolean;
  overlayVisible: boolean;
  settings: AppSettings;
}

