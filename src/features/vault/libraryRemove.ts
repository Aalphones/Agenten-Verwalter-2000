import { revealKeysOf } from '@/features/vault/libraryRows';
import type { LibraryEntry } from '@/features/vault/libraryRows';
import { fileNameOf } from '@/features/vault/libraryPaths';
import type { VaultDeleted } from '@/lib/bindings/VaultDeleted';
import type { VaultRestoreOutcome } from '@/lib/bindings/VaultRestoreOutcome';
import { commandErrorText } from '@/lib/errors';
import { deleteVaultFile, restoreVaultFile } from '@/lib/vault';
import { useEnvironmentStore } from '@/stores/environment';
import { useLibraryStore } from '@/stores/library';

/** Dateien, deren Löschen läuft. Ein zweiter Klick liefe in „Die Datei gibt es nicht“. */
const deletingPaths = new Set<string>();

/** Verschiebt eine Datei ohne Rückfrage in den Papierkorb; die Leiste bietet „Rückgängig“. Während
 *  ihres Speicherns passiert nichts. */
export function deleteLibraryFile({ artifact, file }: LibraryEntry): void {
  const { path } = file;
  if (deletingPaths.has(path) || useLibraryStore.getState().savingPath === path) {
    return;
  }
  deletingPaths.add(path);
  deleteVaultFile(path)
    .then((deleted: VaultDeleted) => {
      useLibraryStore.getState().removeFile(deleted, { artifact, file });
    })
    .catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht gelöscht', reason);
      useLibraryStore
        .getState()
        .failDelete(`„${fileNameOf(path)}“ nicht gelöscht: ${commandErrorText(reason)}`);
    })
    .finally(() => {
      deletingPaths.delete(path);
    });
}

/** „Rückgängig“ der Lösch-Leiste: holt die Datei samt Entwurf zurück und öffnet sie. */
export function undoLibraryDelete(): void {
  const { removal, startRestore } = useLibraryStore.getState();
  if (removal?.kind !== 'deleted' || removal.isRestoring) {
    return;
  }
  const { entry, deleted } = removal;
  const { trashId } = deleted;
  startRestore();
  restoreVaultFile(trashId)
    .then((outcome: VaultRestoreOutcome) => {
      const store = useLibraryStore.getState();
      if (outcome.kind === 'exists') {
        store.blockRestore(trashId);
        return;
      }
      store.finishRestore(trashId);
      store.expand(revealKeysOf(entry));
      store.showArrivedFile(entry, 'restored', outcome.mirror);
      if (outcome.environment !== null) {
        useEnvironmentStore.getState().setStatus(outcome.environment);
      }
    })
    .catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht zurückgeholt', reason);
      useLibraryStore
        .getState()
        .failRestore(trashId, `Nicht zurückgeholt: ${commandErrorText(reason)}`);
    });
}
