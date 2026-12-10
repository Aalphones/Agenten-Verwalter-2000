import { useEffect, useState } from 'react';
import type { StationDetail } from '@/lib/bindings/StationDetail';
import { commandErrorText } from '@/lib/errors';
import { loadStationDetail } from '@/lib/implementation';

interface DetailResult {
  scope: string;
  detail: StationDetail | null;
  error: string | null;
}

export interface StationDetailState {
  detail: StationDetail | null;
  error: string | null;
  isLoading: boolean;
}

/** Holt Startprompt und Bericht einer Station, sobald `enabled` gilt; bei neuer Station oder neuem
 *  `refreshKey` (Start, Fertigmeldung) wird der alte Stand verworfen und neu geladen. */
export function useStationDetail(
  implementationId: string,
  stationId: string,
  refreshKey: string,
  enabled: boolean,
): StationDetailState {
  const [result, setResult] = useState<DetailResult | null>(null);
  const scope: string = `${implementationId}:${stationId}:${refreshKey}`;

  useEffect(() => {
    if (!enabled) {
      return undefined;
    }
    let cancelled: boolean = false;
    loadStationDetail(implementationId, stationId)
      .then((detail: StationDetail): void => {
        if (!cancelled) {
          setResult({ scope, detail, error: null });
        }
      })
      .catch((reason: unknown): void => {
        if (!cancelled) {
          setResult({ scope, detail: null, error: commandErrorText(reason) });
        }
      });
    return (): void => {
      cancelled = true;
    };
  }, [enabled, implementationId, stationId, scope]);

  const current: DetailResult | null = result !== null && result.scope === scope ? result : null;
  return {
    detail: current?.detail ?? null,
    error: current?.error ?? null,
    isLoading: enabled && current === null,
  };
}
