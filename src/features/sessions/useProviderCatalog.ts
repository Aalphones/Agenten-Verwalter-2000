import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { ProviderCatalog } from '@/lib/bindings/ProviderCatalog';
import { loadProviderCatalog } from '@/lib/providers';

/** Lädt den Katalog der aktuellen Cloud-Wahl und folgt Änderungen des Anbieters. */
export function useProviderCatalog(providerId: string | null): ProviderCatalog | null {
  const [loaded, setLoaded] = useState<{ id: string; catalog: ProviderCatalog | null } | null>(
    null,
  );

  useEffect(() => {
    if (providerId === null) return;
    const id = providerId;
    let active = true;
    let request = 0;

    function reload(): void {
      if (!active) return;
      const current = ++request;
      loadProviderCatalog(id, false).then(
        (catalog): void => {
          if (active && request === current) {
            setLoaded({
              id,
              catalog: catalog.catalogRevision === catalog.revision ? catalog : null,
            });
          }
        },
        (): void => {
          if (active && request === current) setLoaded({ id, catalog: null });
        },
      );
    }

    const subscription = listen('providers://changed', reload);
    subscription.then(reload, reload);
    return (): void => {
      active = false;
      subscription
        .then((unlisten): void => {
          unlisten();
        })
        .catch(() => undefined);
    };
  }, [providerId]);

  return loaded?.id === providerId ? loaded.catalog : null;
}
