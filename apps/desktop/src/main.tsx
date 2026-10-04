import { getCurrentWindow } from "@tauri-apps/api/window";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App";
import "./styles.css";

document.documentElement.dataset.window = getCurrentWindow().label;

createRoot(document.getElementById("root")!).render(
  <StrictMode><App /></StrictMode>,
);
