import { useCallback, useEffect, useRef, useState } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import { onContextChanged } from '@/lib/context';
import { loadSessionConsumption } from '@/lib/consumption';
import { commandErrorText } from '@/lib/errors';

const LIVE_REFRESH_MIN_MS = 10_000;

interface ConsumptionResult {
  scope: string;
  receipt: ConsumptionReceipt | null;
  error: string | null;
}

export interface ConsumptionState {
  receipt: ConsumptionReceipt | null;
  error: string | null;
  isLoading: boolean;
  recalculate: () => void;
}

/** Lädt den Verbrauchsbeleg einer Session; bei laufender Session zieht er ihn höchstens alle 10 s nach. */
export function useConsumption(sessionId: string, isRunning: boolean): ConsumptionState {
  const [manualTick, setManualTick] = useState<number>(0);
  const [liveTick, setLiveTick] = useState<number>(0);
  const [result, setResult] = useState<ConsumptionResult | null>(null);
  const scope: string = `${sessionId}:${String(manualTick)}`;
  const scopeRef = useRef<string>(scope);

  useEffect(() => {
    scopeRef.current = scope;
    let cancelled: boolean = false;
    loadSessionConsumption(sessionId)
      .then((receipt: ConsumptionReceipt): void => {
        if (cancelled) {
          return;
        }
        setResult({ scope, receipt, error: null });
      })
      .catch((reason: unknown): void => {
        if (cancelled) {
          return;
        }
        setResult((previous: ConsumptionResult | null): ConsumptionResult => {
          if (previous !== null && previous.scope === scope && previous.receipt !== null) {
            return previous;
          }
          return { scope, receipt: null, error: commandErrorText(reason) };
        });
      });
    return (): void => {
      cancelled = true;
    };
  }, [sessionId, scope, liveTick]);

  useEffect(() => {
    if (!isRunning) {
      return undefined;
    }
    let lastRefresh: number = Date.now();
    let timer: number | null = null;
    let unlisten: (() => void) | null = null;
    let disposed: boolean = false;

    const refresh = (): void => {
      lastRefresh = Date.now();
      timer = null;
      setLiveTick((tick: number): number => tick + 1);
    };

    onContextChanged((event): void => {
      if (event.sessionId !== sessionId || timer !== null) {
        return;
      }
      const wait: number = Math.max(0, LIVE_REFRESH_MIN_MS - (Date.now() - lastRefresh));
      timer = window.setTimeout(refresh, wait);
    })
      .then((stop: () => void): void => {
        if (disposed) {
          stop();
          return;
        }
        unlisten = stop;
      })
      .catch((): void => undefined);

    return (): void => {
      disposed = true;
      if (timer !== null) {
        window.clearTimeout(timer);
      }
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, [sessionId, isRunning]);

  const recalculate = useCallback((): void => {
    setManualTick((tick: number): number => tick + 1);
  }, []);

  const isLoading: boolean = result === null || result.scope !== scope;
  const current: ConsumptionResult | null = isLoading ? null : result;
  return {
    receipt: current === null ? null : current.receipt,
    error: current === null ? null : current.error,
    isLoading,
    recalculate,
  };
}
