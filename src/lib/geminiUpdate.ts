import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { GeminiVersionStatus } from '@/lib/bindings/GeminiVersionStatus';

const GEMINI_UPDATE_CHANGED_EVENT = 'gemini-update://changed';

/** Liest installierte und neueste Version von `agy` neu; kehrt erst nach der Antwort zurück. */
export function loadGeminiVersion(): Promise<GeminiVersionStatus> {
  return invoke<GeminiVersionStatus>('gemini_update_load');
}

/** Führt `agy update` aus; kehrt sofort zurück. Anfang und Ende kommen über
 *  `gemini-update://changed`. */
export async function startGeminiUpdate(): Promise<void> {
  await invoke('gemini_update_run');
}

/** Meldet, wenn eine Aktualisierung beginnt oder endet; danach `loadGeminiVersion` neu laden. */
export function onGeminiUpdateChanged(callback: () => void): Promise<UnlistenFn> {
  return listen(GEMINI_UPDATE_CHANGED_EVENT, (): void => {
    callback();
  });
}
