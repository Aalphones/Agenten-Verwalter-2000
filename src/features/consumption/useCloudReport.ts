import { useCallback, useEffect, useState } from 'react';
import type { CloudReport } from '@/lib/bindings/CloudReport';
import type { CloudScope } from '@/lib/bindings/CloudScope';
import { onChatEntry } from '@/lib/chat';
import { budgetErrorText, loadCloudReport } from '@/lib/cloudLimits';
import { onSessionChanged } from '@/lib/sessions';

const EVENT_REFRESH_MS = 2_000;

interface CloudResult {
  key: string;
  report: CloudReport | null;
  error: string | null;
}

export interface CloudReportState {
  report: CloudReport | null;
  error: string | null;
  reload: () => void;
}

/**
 * Lädt den Cloud-Verbrauch beim Öffnen und nach Ereignissen des Sessionverlaufs oder des
 * Sessionstatus. Ohne Ereignis fragt er nicht nach.
 */
export function useCloudReport(scope: CloudScope): CloudReportState {
  const key: string = JSON.stringify(scope);
  const [tick, setTick] = useState<number>(0);
  const [result, setResult] = useState<CloudResult | null>(null);

  useEffect(() => {
    let isCancelled: boolean = false;
    loadCloudReport(JSON.parse(key) as CloudScope)
      .then((report: CloudReport): void => {
        if (!isCancelled) {
          setResult({ key, report, error: null });
        }
      })
      .catch((reason: unknown): void => {
        if (!isCancelled) {
          setResult({ key, report: null, error: budgetErrorText(reason) });
        }
      });
    return (): void => {
      isCancelled = true;
    };
  }, [key, tick]);

  useEffect(() => {
    const current: CloudScope = JSON.parse(key) as CloudScope;
    let isDisposed: boolean = false;
    let timer: number | null = null;
    const stops: (() => void)[] = [];

    const schedule = (sessionId: string): void => {
      const isForeign: boolean = current.kind === 'session' && current.sessionId !== sessionId;
      if (isForeign || timer !== null) {
        return;
      }
      timer = window.setTimeout((): void => {
        timer = null;
        setTick((value: number): number => value + 1);
      }, EVENT_REFRESH_MS);
    };
    const keep = (stop: () => void): void => {
      if (isDisposed) {
        stop();
        return;
      }
      stops.push(stop);
    };
    const reportFailure = (reason: unknown): void => {
      console.error('Cloud-Verbrauch nicht abonnierbar', reason);
    };

    onChatEntry((event): void => {
      schedule(event.sessionId);
    })
      .then(keep)
      .catch(reportFailure);
    onSessionChanged((summary): void => {
      schedule(summary.id);
    })
      .then(keep)
      .catch(reportFailure);

    return (): void => {
      isDisposed = true;
      if (timer !== null) {
        window.clearTimeout(timer);
      }
      for (const stop of stops) {
        stop();
      }
    };
  }, [key]);

  const reload = useCallback((): void => {
    setTick((value: number): number => value + 1);
  }, []);

  const current: CloudResult | null = result !== null && result.key === key ? result : null;
  return { report: current?.report ?? null, error: current?.error ?? null, reload };
}
