import { listen } from '@tauri-apps/api/event';
import { useEffect, useState } from 'react';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import { listProviders } from '@/lib/providers';

/** Reagiert auch bei offenem Menü auf Änderungen der Anbieter. null bedeutet, dass die Liste fehlt. */
export function useModelProviders(enabled = true): readonly ModelProvider[] | null {
  const [providers, setProviders] = useState<readonly ModelProvider[] | null>(null);

  useEffect(() => {
    if (!enabled) return;
    let active = true;
    let request = 0;

    function reload(): void {
      const current = ++request;
      listProviders().then(
        ({ providers: next }): void => {
          if (active && request === current) setProviders(next);
        },
        (): void => {
          if (active && request === current) setProviders(null);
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
  }, [enabled]);

  return enabled ? providers : null;
}
