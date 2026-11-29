import { useCallback, useEffect, useRef, useState } from 'react';
import type { VaultStatus } from '@/lib/bindings/VaultStatus';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import { commandErrorText } from '@/lib/errors';
import { loadVaultTree, onVaultChanged } from '@/lib/vault';

interface LibraryTreeResult {
  /** `null`, bis der Baum das erste Mal da ist; ein Neuladen behält den alten Stand. */
  tree: VaultTree | null;
  error: string | null;
  reload: () => void;
}

/** Lädt den Baum der Bibliothek beim Einhängen und nach jedem abgeschlossenen Abgleich. */
export function useLibraryTree(): LibraryTreeResult {
  const [tree, setTree] = useState<VaultTree | null>(null);
  const [error, setError] = useState<string | null>(null);
  const latestRequestRef = useRef<number>(0);

  const reload = useCallback((): void => {
    latestRequestRef.current += 1;
    const request: number = latestRequestRef.current;
    loadVaultTree()
      .then((loaded: VaultTree) => {
        if (request === latestRequestRef.current) {
          setTree(loaded);
          setError(null);
        }
      })
      .catch((reason: unknown) => {
        console.error('Baum der Bibliothek nicht geladen', reason);
        if (request === latestRequestRef.current) {
          setError(commandErrorText(reason));
        }
      });
  }, []);

  useEffect(() => {
    reload();
    const unlisten = onVaultChanged((status: VaultStatus) => {
      if (status.state !== 'scanning') {
        reload();
      }
    });
    return (): void => {
      latestRequestRef.current += 1;
      unlisten
        .then((stop: () => void) => {
          stop();
        })
        .catch((reason: unknown) => {
          console.error('Änderungen der Bibliothek nicht abonnierbar', reason);
        });
    };
  }, [reload]);

  return { tree, error, reload };
}
