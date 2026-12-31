import { listen } from '@tauri-apps/api/event';
import { useCallback, useEffect, useState } from 'react';
import type { ProviderCatalog } from '@/lib/bindings/ProviderCatalog';
import { loadProviderCatalog } from '@/lib/providers';

export interface ProviderCatalogState {
  readonly catalog: ProviderCatalog | null;
  readonly isLoading: boolean;
  readonly failure: string | null;
  readonly refresh: () => void;
}

interface CatalogLoadEntry {
  readonly id: string;
  readonly attempt: number;
  readonly catalog: ProviderCatalog | null;
  readonly failure: string | null;
}

/** Lädt den Katalog eines Anbieters samt Lade- und Fehlerzustand und folgt Änderungen des Anbieters. */
export function useProviderCatalogState(providerId: string | null): ProviderCatalogState {
  const [refreshState, setRefreshState] = useState<{ readonly id: string; readonly count: number }>(
    { id: '', count: 0 },
  );
  const [loaded, setLoaded] = useState<CatalogLoadEntry | null>(null);
  const attempt: number =
    providerId !== null && refreshState.id === providerId ? refreshState.count : 0;

  useEffect(() => {
    if (providerId === null) {
      return undefined;
    }
    const id: string = providerId;
    let active = true;
    let request = 0;
    let refreshing = attempt > 0;

    function load(shouldRefresh: boolean): void {
      if (!active) {
        return;
      }
      const current: number = ++request;
      loadProviderCatalog(id, shouldRefresh).then(
        (catalog: ProviderCatalog): void => {
          refreshing = false;
          if (active && request === current) {
            setLoaded({ id, attempt, catalog, failure: null });
          }
        },
        (reason: unknown): void => {
          refreshing = false;
          if (!active || request !== current) {
            return;
          }
          const failure: string = typeof reason === 'string' ? reason : 'access';
          setLoaded((previous: CatalogLoadEntry | null): CatalogLoadEntry => ({
            id,
            attempt,
            catalog: failure === 'conflict' || previous?.id !== id ? null : previous.catalog,
            failure,
          }));
        },
      );
    }

    const subscription = listen('providers://changed', (): void => {
      // Ein erzwungener Abruf sendet selbst dieses Ereignis. Seine Antwort enthält den konkreten Fehler.
      if (!refreshing) load(false);
    });
    const initialLoad = (): void => {
      load(attempt > 0);
    };
    subscription.then(initialLoad, initialLoad);

    return (): void => {
      active = false;
      subscription
        .then((unlisten): void => {
          unlisten();
        })
        .catch(() => undefined);
    };
  }, [providerId, attempt]);

  const refresh = useCallback((): void => {
    if (providerId === null) {
      return;
    }
    setRefreshState((previous: { readonly id: string; readonly count: number }) => ({
      id: providerId,
      count: previous.id === providerId ? previous.count + 1 : 1,
    }));
  }, [providerId]);

  if (providerId === null) {
    return { catalog: null, isLoading: false, failure: null, refresh };
  }
  const currentEntry: CatalogLoadEntry | null = loaded?.id === providerId ? loaded : null;
  return {
    catalog: currentEntry?.catalog ?? null,
    isLoading: currentEntry === null || currentEntry.attempt !== attempt,
    failure: currentEntry?.failure ?? null,
    refresh,
  };
}

/** Lädt den Katalog der aktuellen Cloud-Wahl und folgt Änderungen des Anbieters. */
export function useProviderCatalog(providerId: string | null): ProviderCatalog | null {
  const { catalog } = useProviderCatalogState(providerId);
  if (catalog === null || catalog.catalogRevision !== catalog.revision) {
    return null;
  }
  return catalog;
}
