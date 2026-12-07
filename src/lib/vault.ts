import { invoke } from '@tauri-apps/api/core';
import { listen, type Event, type UnlistenFn } from '@tauri-apps/api/event';
import type { VaultDeleted } from '@/lib/bindings/VaultDeleted';
import type { VaultQuery } from '@/lib/bindings/VaultQuery';
import type { VaultRestoreOutcome } from '@/lib/bindings/VaultRestoreOutcome';
import type { VaultSearchResult } from '@/lib/bindings/VaultSearchResult';
import type { VaultStatus } from '@/lib/bindings/VaultStatus';
import type { VaultText } from '@/lib/bindings/VaultText';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultWrite } from '@/lib/bindings/VaultWrite';
import type { VaultWriteOutcome } from '@/lib/bindings/VaultWriteOutcome';

const VAULT_CHANGED_EVENT = 'vault://changed';

/** Stand des Developer Vault; schreibt nichts.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} */
export function loadVaultStatus(): Promise<VaultStatus> {
  return invoke<VaultStatus>('vault_status');
}

/** Schreibt README.md, AGENTS.md und inbox/ in den leeren Vault-Ordner und gibt den neuen Stand zurück.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (Vault nicht bereit oder
 *    Ordner nicht leer), `io` */
export function createVaultSkeleton(): Promise<VaultStatus> {
  return invoke<VaultStatus>('vault_create_skeleton');
}

/** Stößt den Abgleich im Hintergrund an und kehrt sofort zurück; den Verlauf meldet `onVaultChanged`.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} */
export async function rescanVault(): Promise<void> {
  await invoke('vault_rescan');
}

/** Meldet jeden Zustandswechsel des Vault. */
export function onVaultChanged(callback: (status: VaultStatus) => void): Promise<UnlistenFn> {
  return listen<VaultStatus>(VAULT_CHANGED_EVENT, (event: Event<VaultStatus>) => {
    callback(event.payload);
  });
}

/** Sucht in der Bibliothek für das Suchfeld des Bereichs; der Core begrenzt `limit` auf 1 bis 200.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz, wenn der Vault
 *    nicht eingerichtet, nicht erreichbar oder der Index nicht lesbar ist */
export function findInVault(query: VaultQuery): Promise<VaultSearchResult> {
  return invoke<VaultSearchResult>('vault_find', { query });
}

/** Öffnet eine eingelesene Datei oder einen Ordner mit dem Standardprogramm, mit `reveal` zeigt der
 *  Explorer den Eintrag. `path` ist relativ zum Vault.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (Pfad nicht eingelesen oder
 *    außerhalb des Vault), `io` */
export async function openVaultPath(path: string, reveal: boolean): Promise<void> {
  await invoke('vault_open', { path, reveal });
}

/** Alle Dateien des Suchindex als Baum je Artefakt, mit Gruppe und Untergruppe.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (Bibliothek nicht bereit) */
export function loadVaultTree(): Promise<VaultTree> {
  return invoke<VaultTree>('vault_tree');
}

/** Der Text einer Datei der Bibliothek samt Hash, Zeilenende und BOM. `path` ist relativ zur
 *  Bibliothek.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (außerhalb,
 *    nicht erlaubt, zu groß, keine Textdatei), `io` */
export function readVaultText(path: string): Promise<VaultText> {
  return invoke<VaultText>('vault_read_text', { path });
}

/** Speichert eine Datei oder legt sie an und spiegelt, was zum Abgleich gehört. `changed` und
 *  `exists` im Ergebnis heißen: nichts geschrieben.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (außerhalb,
 *    nicht erlaubt, Typ nicht bearbeitbar, Ordner fehlt), `io` */
export function writeVaultText(request: VaultWrite): Promise<VaultWriteOutcome> {
  return invoke<VaultWriteOutcome>('vault_write_text', { request });
}

/** Verschiebt eine Datei in den Papierkorb des Verwalters; `trashId` holt sie zurück.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (außerhalb,
 *    nicht erlaubt, fehlt), `io` */
export function deleteVaultFile(path: string): Promise<VaultDeleted> {
  return invoke<VaultDeleted>('vault_delete_file', { path });
}

/** Holt eine gelöschte Datei an ihren Ort zurück; `exists` im Ergebnis heißt: nichts überschrieben.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` (Eintrag fehlt), `io` */
export function restoreVaultFile(trashId: string): Promise<VaultRestoreOutcome> {
  return invoke<VaultRestoreOutcome>('vault_restore_file', { trashId });
}

/** Die Adresse einer Datei der Bibliothek im Artefakt-Server, etwa als Quelle der HTML-Vorschau; mit
 *  angehängtem `?view=1` liefert er stattdessen ihre Betrachter-Seite. Gilt bis zum Ende der App.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (Bibliothek
 *    nicht bereit, außerhalb, nicht erlaubt, Server nicht gestartet) */
export function vaultPreviewUrl(path: string): Promise<string> {
  return invoke<string>('vault_preview_url', { path });
}

/** Adresse der Seite, die den `block`-ten `html`-Block (ab 0) einer Markdown-Datei der Bibliothek
 *  lebend zeigt; `candidate`: mit den Operationen dieses Design-Vorschlags. Ob es Datei und Block
 *  gibt, prüft erst die Anfrage.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal` mit einem Satz (Bibliothek
 *    nicht bereit, außerhalb, nicht erlaubt, Server nicht gestartet) */
export function vaultExampleUrl(
  path: string,
  block: number,
  theme: 'hell' | 'dunkel',
  candidate?: number,
): Promise<string> {
  return invoke<string>('vault_example_url', { path, block, theme, candidate: candidate ?? null });
}
