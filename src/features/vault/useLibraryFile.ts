import { useCallback, useEffect, useState } from 'react';
import type { VaultText } from '@/lib/bindings/VaultText';
import { commandErrorText } from '@/lib/errors';
import { readVaultText } from '@/lib/vault';
import { useLibraryStore } from '@/stores/library';
import type { LibrarySaved } from '@/stores/library';

/** Liest eine bearbeitbare Datei beim Öffnen und nach jeder Änderung auf der Platte (`stamp`) in
 *  den Store. Gibt eine Funktion zurück, die erneut liest. */
export function useLibraryFile(path: string, stamp: number, isEnabled: boolean): () => void {
  const [attempt, setAttempt] = useState<number>(0);

  useEffect(() => {
    if (!isEnabled) {
      return undefined;
    }
    const controller = new AbortController();
    const savedBefore: LibrarySaved | null = useLibraryStore.getState().lastSaved;
    // Ein Speichern während des Lesens macht die Antwort alt.
    function isOutdated(): boolean {
      const saved: LibrarySaved | null = useLibraryStore.getState().lastSaved;
      return controller.signal.aborted || saved?.savedAtMs !== savedBefore?.savedAtMs;
    }
    readVaultText(path)
      .then((file: VaultText) => {
        if (!isOutdated()) {
          useLibraryStore.getState().receiveFile(file);
        }
      })
      .catch((reason: unknown) => {
        console.error('Datei der Bibliothek nicht gelesen', reason);
        if (!isOutdated()) {
          useLibraryStore.getState().failLoad(path, commandErrorText(reason));
        }
      });
    return (): void => {
      controller.abort();
    };
  }, [path, stamp, isEnabled, attempt]);

  return useCallback((): void => {
    setAttempt((previous: number) => previous + 1);
  }, []);
}
