type BrowserApi = typeof chrome;

export const browserApi: BrowserApi = (
  globalThis as typeof globalThis & { browser?: BrowserApi }
).browser ?? chrome;

export async function storageGet<T extends Record<string, unknown>>(
  defaults: T,
): Promise<T> {
  return (await browserApi.storage.local.get(defaults)) as T;
}

