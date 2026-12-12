import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { CodexVersionStatus } from '@/lib/bindings/CodexVersionStatus';

const CODEX_UPDATE_CHANGED_EVENT = 'codex-update://changed';

/** Liest installierte und jüngste Version der Codex-Erweiterung neu; kehrt erst nach der Antwort
 *  zurück (höchstens 25 s). */
export function loadCodexVersion(): Promise<CodexVersionStatus> {
  return invoke<CodexVersionStatus>('codex_update_load');
}

/** Aktualisiert die Erweiterung über VS Code; kehrt sofort zurück. Anfang und Ende kommen über
 *  `codex-update://changed`. */
export async function startCodexUpdate(): Promise<void> {
  await invoke('codex_update_run');
}

/** Meldet, wenn eine Aktualisierung beginnt oder endet; danach `loadCodexVersion` neu laden. */
export function onCodexUpdateChanged(callback: () => void): Promise<UnlistenFn> {
  return listen(CODEX_UPDATE_CHANGED_EVENT, (): void => {
    callback();
  });
}
