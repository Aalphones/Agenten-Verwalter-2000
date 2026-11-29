import type { VaultText } from '@/lib/bindings/VaultText';
import type { VaultWriteOutcome } from '@/lib/bindings/VaultWriteOutcome';
import { commandErrorText } from '@/lib/errors';
import type { LibraryDraft } from '@/lib/libraryDrafts';
import { readVaultText, writeVaultText } from '@/lib/vault';
import { useEnvironmentStore } from '@/stores/environment';
import { useLibraryStore } from '@/stores/library';

async function save(path: string, draft: LibraryDraft, force: boolean): Promise<void> {
  const { text, lineEnding, bom }: LibraryDraft = draft;
  const outcome: VaultWriteOutcome = await writeVaultText({
    path,
    text,
    expectedHash: draft.baseHash,
    force,
    lineEnding,
    bom,
  });
  switch (outcome.kind) {
    case 'saved':
      useLibraryStore
        .getState()
        .finishSave({ path, text, hash: outcome.hash, lineEnding, bom }, outcome.mirror);
      if (outcome.environment !== null) {
        useEnvironmentStore.getState().setStatus(outcome.environment);
      }
      return;
    case 'changed':
      useLibraryStore.getState().reportConflict(path, outcome.modifiedMs);
      return;
    case 'exists':
      // Nur beim Anlegen (`expectedHash: null`); hier gibt es immer einen Stand zum Vergleichen.
      useLibraryStore.getState().failSave(path, 'Die Datei gibt es schon.');
      return;
  }
}

/** Speichert den Entwurf einer Datei; ohne Entwurf oder während eines Speicherns passiert nichts.
 *  `force` überschreibt eine fremde Änderung. Fehler stehen danach im Store. */
export function saveLibraryDraft(path: string, force: boolean): void {
  const store = useLibraryStore.getState();
  const draft: LibraryDraft | undefined = store.drafts[path];
  if (draft === undefined || store.savingPath !== null) {
    return;
  }
  store.startSave(path);
  save(path, draft, force).catch((reason: unknown) => {
    console.error('Datei der Bibliothek nicht gespeichert', reason);
    useLibraryStore.getState().failSave(path, `Nicht gespeichert: ${commandErrorText(reason)}`);
  });
}

/** Liest die Datei neu und verwirft den Entwurf; erst das gelungene Lesen verwirft. */
export function reloadDiscardingDraft(path: string): void {
  useLibraryStore.getState().closeConflict();
  readVaultText(path)
    .then((file: VaultText) => {
      const store = useLibraryStore.getState();
      store.receiveFile(file);
      store.discardDraft(path);
    })
    .catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht neu geladen', reason);
      useLibraryStore.getState().failSave(path, `Nicht neu geladen: ${commandErrorText(reason)}`);
    });
}
