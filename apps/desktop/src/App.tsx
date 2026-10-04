import { getCurrentWindow } from "@tauri-apps/api/window";
import { Overlay } from "./components/Overlay";
import { Settings } from "./components/Settings";
import { useDesktopState } from "./hooks/useDesktopState";

export default function App() {
  const [state, setState, error] = useDesktopState();
  if (error) {
    return (
      <div className="startup-error">
        <strong>Music Lir could not start its interface.</strong>
        <span>{error}</span>
        <span>Quit Music Lir from the tray, then start it again.</span>
      </div>
    );
  }
  if (!state) return <div className="loading">Starting Music Lir…</div>;
  return getCurrentWindow().label === "settings" ? (
    <Settings state={state} onChange={setState} />
  ) : (
    <Overlay state={state} />
  );
}
