import { browserApi, storageGet } from "./browser-api";

const endpoint = document.querySelector<HTMLInputElement>("#endpoint")!;
const token = document.querySelector<HTMLInputElement>("#token")!;
const status = document.querySelector<HTMLElement>("#status")!;
const form = document.querySelector<HTMLFormElement>("form")!;

async function load(): Promise<void> {
  const settings = await storageGet({
    endpoint: "ws://127.0.0.1:48731/ws",
    token: "",
    connectionStatus: "Not connected",
  });
  endpoint.value = settings.endpoint;
  token.value = settings.token;
  status.innerText = settings.connectionStatus;
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  await browserApi.storage.local.set({
    endpoint: endpoint.value.trim(),
    token: token.value.trim(),
    connectionStatus: "Reconnecting…",
  });
  status.innerText = "Saved. Reconnecting…";
});

browserApi.storage.onChanged.addListener((changes) => {
  if (changes.connectionStatus?.newValue) {
    status.innerText = String(changes.connectionStatus.newValue);
  }
});

void load();

