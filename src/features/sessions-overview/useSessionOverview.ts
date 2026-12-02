import { useCallback, useEffect, useState } from 'react';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { SessionOverview } from '@/lib/bindings/SessionOverview';
import { loadSessionOverview } from '@/lib/consumption';
import { commandErrorText } from '@/lib/errors';
import { loadMemoryDetails } from '@/lib/memory';

const REFRESH_INTERVAL_MS = 15_000;

interface SessionOverviewResult {
  overview: SessionOverview | null;
  /** Prozessmessung für RAM, Rückfrage-Regel und Waisen; `null`, solange sie fehlt. */
  details: MemoryDetails | null;
  /** Fehlersatz der letzten Abfrage; `null`, wenn sie gelang. */
  error: string | null;
  /** Lädt sofort neu, etwa nach dem Beenden eines Agenten. */
  reload: () => void;
}

/** Kosten, Anteil und Prognose je Session plus Prozessmessung: lädt beim Einhängen und danach alle
 *  15 s, solange `isEnabled` gilt. Der letzte gute Stand bleibt bei einem Fehler stehen. */
export function useSessionOverview(isEnabled: boolean): SessionOverviewResult {
  const [overview, setOverview] = useState<SessionOverview | null>(null);
  const [details, setDetails] = useState<MemoryDetails | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tick, setTick] = useState<number>(0);

  const reload = useCallback((): void => {
    setTick((current: number) => current + 1);
  }, []);

  useEffect(() => {
    if (!isEnabled) {
      return undefined;
    }
    const controller = new AbortController();

    function load(): void {
      loadSessionOverview()
        .then((loaded: SessionOverview) => {
          if (!controller.signal.aborted) {
            setOverview(loaded);
            setError(null);
          }
        })
        .catch((reason: unknown) => {
          if (!controller.signal.aborted) {
            setError(commandErrorText(reason));
          }
        });
      // Ohne Prozessmessung fehlen nur RAM und Waisen; die Übersicht bleibt brauchbar.
      loadMemoryDetails()
        .then((loaded: MemoryDetails) => {
          if (!controller.signal.aborted) {
            setDetails(loaded);
          }
        })
        .catch(() => undefined);
    }

    load();
    const timer: number = window.setInterval(load, REFRESH_INTERVAL_MS);
    return (): void => {
      controller.abort();
      window.clearInterval(timer);
    };
  }, [isEnabled, tick]);

  return {
    overview: isEnabled ? overview : null,
    details: isEnabled ? details : null,
    error: isEnabled ? error : null,
    reload,
  };
}
