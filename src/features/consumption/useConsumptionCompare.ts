import { useCallback, useEffect, useState } from 'react';
import type { BackfillState } from '@/lib/bindings/BackfillState';
import type { CompareFilter } from '@/lib/bindings/CompareFilter';
import type { CompareView } from '@/lib/bindings/CompareView';
import { loadConsumptionCompare, onConsumptionBackfill } from '@/lib/consumption';
import { commandErrorText } from '@/lib/errors';

interface CompareResult {
  scope: string;
  view: CompareView | null;
  error: string | null;
}

export interface ConsumptionCompareState {
  /** Letzter geladener Stand; bleibt beim Filterwechsel stehen, bis der neue da ist. */
  view: CompareView | null;
  error: string | null;
  isLoading: boolean;
  /** Fortschritt des Nachrechnens; `null`, solange nichts läuft. */
  backfill: BackfillState | null;
  reload: () => void;
}

function scopeOf(filter: CompareFilter, tick: number): string {
  return `${String(filter.rangeDays)}|${filter.stage}|${String(filter.modelFamily)}|${String(tick)}`;
}

/**
 * Lädt den Vergleich für den Filter. Rechnet der Core Verläufe nach, zeigt `backfill` den Fortschritt;
 * nach dem Ende lädt der Hook neu.
 */
export function useConsumptionCompare(filter: CompareFilter): ConsumptionCompareState {
  const [tick, setTick] = useState<number>(0);
  const [result, setResult] = useState<CompareResult | null>(null);
  const [progress, setProgress] = useState<BackfillState | null>(null);
  const scope: string = scopeOf(filter, tick);

  useEffect(() => {
    let isCancelled: boolean = false;
    loadConsumptionCompare(filter)
      .then((view: CompareView): void => {
        if (isCancelled) {
          return;
        }
        setResult({ scope, view, error: null });
        setProgress(view.backfill.running ? view.backfill : null);
      })
      .catch((reason: unknown): void => {
        if (isCancelled) {
          return;
        }
        setResult((previous: CompareResult | null): CompareResult => ({
          scope,
          view: previous?.view ?? null,
          error: commandErrorText(reason),
        }));
      });
    return (): void => {
      isCancelled = true;
    };
    // `scope` bündelt den Filter und den Neulade-Zähler.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [scope]);

  useEffect(() => {
    let isDisposed: boolean = false;
    let unlisten: (() => void) | null = null;
    onConsumptionBackfill((state: BackfillState): void => {
      if (state.running) {
        setProgress(state);
        return;
      }
      setProgress(null);
      setTick((value: number): number => value + 1);
    })
      .then((stop: () => void): void => {
        if (isDisposed) {
          stop();
          return;
        }
        unlisten = stop;
      })
      .catch((reason: unknown): void => {
        console.error('Nachrechnen nicht abonnierbar', reason);
      });
    return (): void => {
      isDisposed = true;
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, []);

  const reload = useCallback((): void => {
    setTick((value: number): number => value + 1);
  }, []);

  return {
    view: result?.view ?? null,
    error: result !== null && result.scope === scope ? result.error : null,
    isLoading: result === null || result.scope !== scope,
    backfill: progress,
    reload,
  };
}
