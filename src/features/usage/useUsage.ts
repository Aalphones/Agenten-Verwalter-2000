import { useEffect, useRef, useState } from 'react';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { UsageOverview } from '@/lib/bindings/UsageOverview';
import type { UsageProvider } from '@/lib/bindings/UsageProvider';
import { loadUsage, onUsageChanged, refreshUsage } from '@/lib/usage';

const REFRESH_INTERVAL_MS = 300_000;

function requestRefresh(provider: UsageProvider): void {
  refreshUsage(false, provider).catch((reason: unknown) => {
    console.error('Kontingent nicht abrufbar', reason);
  });
}

/** Die Kontingente: beim Einhängen geladen, bei jedem `usage://changed` nachgeladen. Das von Claude
 *  wird beim Einhängen, beim Öffnen des Fensters und alle 5 Minuten (nur bei sichtbarem Fenster)
 *  angefragt, die von Codex und Gemini nur bei offenem Fenster und nutzbarer Betriebsart. */
export function useUsage(isOpen: boolean): UsageOverview | null {
  const [overview, setOverview] = useState<UsageOverview | null>(null);
  const requestRef = useRef<number>(0);
  const hasCodex: boolean = overview !== null && overview.codex !== null;
  const hasGemini: boolean = overview !== null && overview.gemini !== null;

  useEffect(() => {
    const controller = new AbortController();
    let unlisten: UnlistenFn | null = null;

    // Nur die jüngste Antwort zählt: Ereignisse und Einhängen lassen Ladevorgänge überlappen.
    function load(): void {
      requestRef.current += 1;
      const request: number = requestRef.current;
      loadUsage()
        .then((loaded: UsageOverview) => {
          if (!controller.signal.aborted && requestRef.current === request) {
            setOverview(loaded);
          }
        })
        .catch((reason: unknown) => {
          console.error('Kontingent nicht ladbar', reason);
        });
    }

    // Erst abonnieren, dann anfragen: das Ende des Abrufs käme sonst womöglich vor dem Abo.
    onUsageChanged(load)
      .then((stop: UnlistenFn) => {
        if (controller.signal.aborted) {
          stop();
          return;
        }
        unlisten = stop;
        load();
        requestRefresh('claude');
      })
      .catch((reason: unknown) => {
        console.error('Kontingent-Ereignisse nicht abonnierbar', reason);
      });

    return (): void => {
      controller.abort();
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, []);

  useEffect(() => {
    const timer: number = window.setInterval(() => {
      if (document.visibilityState === 'visible') {
        requestRefresh('claude');
      }
    }, REFRESH_INTERVAL_MS);
    return (): void => {
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    if (isOpen) {
      requestRefresh('claude');
    }
  }, [isOpen]);

  // Eigener Effekt: wird Codex erst bei offenem Fenster nutzbar, wird nur Codex nachgefragt.
  useEffect(() => {
    if (isOpen && hasCodex) {
      requestRefresh('codex');
    }
  }, [isOpen, hasCodex]);

  useEffect(() => {
    if (isOpen && hasGemini) {
      requestRefresh('gemini');
    }
  }, [isOpen, hasGemini]);

  return overview;
}
