import { useCallback, useEffect, useState } from 'react';
import type { ImplementationConsumption } from '@/lib/bindings/ImplementationConsumption';
import { loadImplementationConsumption } from '@/lib/consumption';
import { commandErrorText } from '@/lib/errors';

interface ConsumptionResult {
  scope: string;
  data: ImplementationConsumption | null;
  error: string | null;
  fetchedAt: number | null;
}

export interface ImplementationConsumptionState {
  data: ImplementationConsumption | null;
  error: string | null;
  fetchedAt: number | null;
  isLoading: boolean;
  recalculate: () => void;
}

/** Lädt die Verbrauchswerte der Stationen einer Umsetzung erneut auf Anforderung. */
export function useImplementationConsumption(
  implementationId: string,
): ImplementationConsumptionState {
  const [revision, setRevision] = useState<number>(0);
  const [result, setResult] = useState<ConsumptionResult | null>(null);
  const scope: string = `${implementationId}:${String(revision)}`;

  useEffect(() => {
    let cancelled: boolean = false;
    loadImplementationConsumption(implementationId)
      .then((data: ImplementationConsumption): void => {
        if (cancelled) {
          return;
        }
        setResult({ scope, data, error: null, fetchedAt: Date.now() });
      })
      .catch((reason: unknown): void => {
        if (cancelled) {
          return;
        }
        setResult({ scope, data: null, error: commandErrorText(reason), fetchedAt: null });
      });
    return (): void => {
      cancelled = true;
    };
  }, [implementationId, scope]);

  const recalculate = useCallback((): void => {
    setRevision((current: number): number => current + 1);
  }, []);
  const isLoading: boolean = result === null || result.scope !== scope;
  const current: ConsumptionResult | null = isLoading ? null : result;

  return {
    data: current?.data ?? null,
    error: current?.error ?? null,
    fetchedAt: current?.fetchedAt ?? null,
    isLoading,
    recalculate,
  };
}
