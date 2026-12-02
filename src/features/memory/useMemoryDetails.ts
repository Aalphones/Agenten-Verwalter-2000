import { useCallback, useEffect, useState } from 'react';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import { commandErrorText } from '@/lib/errors';
import { loadMemoryDetails } from '@/lib/memory';

const REFRESH_INTERVAL_MS = 5000;

interface MemoryDetailsResult {
  details: MemoryDetails | null;
  /** Fehlersatz der letzten Messung; `null`, wenn sie gelang. */
  error: string | null;
  /** Lädt sofort neu, etwa nach dem Beenden eines Prozesses. */
  reload: () => void;
}

/** Prozessliste des Speicher-Fensters: lädt beim Einhängen und danach alle 5 s, solange das
 *  Fenster offen ist. Der letzte gute Stand bleibt bei einem Fehler stehen. */
export function useMemoryDetails(): MemoryDetailsResult {
  const [details, setDetails] = useState<MemoryDetails | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [tick, setTick] = useState<number>(0);

  const reload = useCallback((): void => {
    setTick((current: number) => current + 1);
  }, []);

  useEffect(() => {
    const controller = new AbortController();

    function load(): void {
      loadMemoryDetails()
        .then((loaded: MemoryDetails) => {
          if (!controller.signal.aborted) {
            setDetails(loaded);
            setError(null);
          }
        })
        .catch((reason: unknown) => {
          if (!controller.signal.aborted) {
            setError(commandErrorText(reason));
          }
        });
    }

    load();
    const timer: number = window.setInterval(load, REFRESH_INTERVAL_MS);
    return (): void => {
      controller.abort();
      window.clearInterval(timer);
    };
  }, [tick]);

  return { details, error, reload };
}
