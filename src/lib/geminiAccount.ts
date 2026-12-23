import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AccountStatus } from '@/lib/bindings/AccountStatus';

const GEMINI_ACCOUNT_CHANGED_EVENT = 'gemini-account://changed';

/** Liest das Google-Konto von `agy` neu; kehrt erst nach der Antwort zurück (höchstens 15 s). */
export function loadGeminiAccount(): Promise<AccountStatus> {
  return invoke<AccountStatus>('gemini_account_load');
}

/** Startet die Anmeldung über `agy` (bei bestehender vorher die Abmeldung); kehrt sofort zurück.
 *  Anfang und Ende der Anmeldung kommen über `gemini-account://changed`. */
export async function startGeminiAccountLogin(): Promise<void> {
  await invoke('gemini_account_login');
}

/** Meldet, wenn eine Anmeldung beginnt oder endet; danach `loadGeminiAccount` neu laden. */
export function onGeminiAccountChanged(callback: () => void): Promise<UnlistenFn> {
  return listen(GEMINI_ACCOUNT_CHANGED_EVENT, (): void => {
    callback();
  });
}
