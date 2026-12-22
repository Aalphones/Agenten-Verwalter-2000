import { invoke } from '@tauri-apps/api/core';

/** Meldet dem Diagnose-Protokoll, dass die Anzeige `millis` stand. Ein Fehler wird verworfen: die Meldung darf nie selbst stören. */
export function reportUiStall(millis: number, focused: boolean): void {
  invoke('diagnostics_ui_stall', { millis: Math.round(millis), focused }).catch((): void => {});
}

/** Meldet einen langsamen Vorgang der Oberfläche; `what` ist ein fester Name aus Kleinbuchstaben und Bindestrich. */
export function reportUiSlow(what: string, millis: number): void {
  invoke('diagnostics_ui_slow', { what, millis: Math.round(millis) }).catch((): void => {});
}
