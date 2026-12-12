import { useCallback, useEffect, useRef, useState } from 'react';
import type { UnlistenFn } from '@tauri-apps/api/event';

/** Woher eine Versionszeile ihren Stand liest und wie sie die Aktualisierung anstößt. */
export interface VersionSource<T> {
  /** Für Meldungen in der Konsole, z. B. „Claude-Kommandozeile“. */
  name: string;
  load: () => Promise<T>;
  /** Meldet Anfang und Ende einer Aktualisierung. */
  subscribe: (callback: () => void) => Promise<UnlistenFn>;
  start: () => Promise<void>;
}

export interface VersionView<T> {
  /** `null`, bis der erste Lesevorgang zurück ist. */
  status: T | null;
  isLoading: boolean;
  /** Fragt die Versionen erneut ab. */
  check: () => void;
  update: () => void;
}

/** Der Stand einer Versionszeile: beim Einhängen gelesen, bei jedem Ereignis der Quelle (Anfang und
 *  Ende einer Aktualisierung) neu gelesen. `source` muss über Renderings hinweg dieselbe sein. */
export function useVersionStatus<T>(source: VersionSource<T>): VersionView<T> {
  const [status, setStatus] = useState<T | null>(null);
  const [isLoading, setIsLoading] = useState<boolean>(true);
  const requestRef = useRef<number>(0);
  const isAliveRef = useRef<boolean>(true);

  // Nur die jüngste Antwort zählt: das Lesen dauert bis zu 25 s, Ereignisse überlappen es.
  const load = useCallback((): void => {
    requestRef.current += 1;
    const request: number = requestRef.current;
    setIsLoading(true);
    source
      .load()
      .then((loaded: T) => {
        if (isAliveRef.current && requestRef.current === request) {
          setStatus(loaded);
          setIsLoading(false);
        }
      })
      .catch((reason: unknown) => {
        console.error(`Version von ${source.name} nicht ladbar`, reason);
        if (isAliveRef.current && requestRef.current === request) {
          setIsLoading(false);
        }
      });
  }, [source]);

  useEffect(() => {
    isAliveRef.current = true;
    let unlisten: UnlistenFn | null = null;

    // Erst abonnieren, dann laden: das Ende der Aktualisierung käme sonst womöglich vor dem Abo.
    source
      .subscribe(load)
      .then((stop: UnlistenFn) => {
        if (!isAliveRef.current) {
          stop();
          return;
        }
        unlisten = stop;
        load();
      })
      .catch((reason: unknown) => {
        console.error('Update-Ereignisse nicht abonnierbar', reason);
      });

    return (): void => {
      isAliveRef.current = false;
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, [load, source]);

  function update(): void {
    source.start().catch((reason: unknown) => {
      console.error('Aktualisierung nicht gestartet', reason);
    });
  }

  return { status, isLoading, check: load, update };
}
