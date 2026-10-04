import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import type { DesktopState } from "../types";

export function useDesktopState(): [
  DesktopState | undefined,
  (next: DesktopState) => void,
  string | undefined,
] {
  const [state, setState] = useState<DesktopState>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    let active = true;
    const refresh = async () => {
      try {
        const next = await invoke<DesktopState>("get_desktop_state");
        if (active) {
          setState(next);
          setError(undefined);
        }
      } catch (reason) {
        if (active) setError(reason instanceof Error ? reason.message : String(reason));
      }
    };
    void refresh();
    const unlisten = listen<DesktopState>("desktop-state", (event) => {
      if (active) setState(event.payload);
    });
    const refreshWhenVisible = () => {
      if (document.visibilityState === "visible") void refresh();
    };
    window.addEventListener("focus", refreshWhenVisible);
    document.addEventListener("visibilitychange", refreshWhenVisible);
    return () => {
      active = false;
      window.removeEventListener("focus", refreshWhenVisible);
      document.removeEventListener("visibilitychange", refreshWhenVisible);
      void unlisten.then((dispose) => dispose());
    };
  }, []);

  return [state, setState, error];
}
