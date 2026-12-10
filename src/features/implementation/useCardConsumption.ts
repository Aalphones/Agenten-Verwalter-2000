import { useEffect, useRef, useState } from 'react';
import { useImplementationConsumption } from '@/features/consumption/useImplementationConsumption';
import type { ImplementationConsumption } from '@/lib/bindings/ImplementationConsumption';
import type { StationState } from '@/lib/bindings/StationState';

/** Messung: 241 ms für die größte Umsetzung (14 Stationen, Release-Build), also darf es im Minutentakt sein. */
const REFRESH_INTERVAL_MS = 60_000;
const LIVE_STATES: readonly StationState[] = ['running', 'starting'];

interface Held {
  implementationId: string;
  data: ImplementationConsumption;
}

/** Verbrauch der Umsetzung für die Kartei. Lädt neu bei Fokuswechsel, bei Zustandswechsel der Station im
 *  Fokus und, solange sie läuft, jede Minute. Beim Nachladen bleibt der letzte Stand stehen; ein Fehler
 *  zeigt nichts an (`null`). */
export function useCardConsumption(
  implementationId: string,
  focusedId: string | null,
  focusedState: StationState | null,
): ImplementationConsumption | null {
  const { data, recalculate } = useImplementationConsumption(implementationId);
  const [held, setHeld] = useState<Held | null>(null);
  const triggerKey: string = `${focusedId ?? ''}:${focusedState ?? ''}`;
  const previousKey = useRef<string>(triggerKey);
  const isLive: boolean = focusedState !== null && LIVE_STATES.includes(focusedState);

  // Der Hook liefert beim Nachladen kurz `null`; die Anzeige behält bis zur neuen Antwort den letzten Stand.
  if (data !== null && (held === null || held.data !== data)) {
    setHeld({ implementationId, data });
  }

  useEffect(() => {
    if (previousKey.current === triggerKey) {
      return;
    }
    previousKey.current = triggerKey;
    recalculate();
  }, [triggerKey, recalculate]);

  useEffect(() => {
    if (!isLive) {
      return undefined;
    }
    const timer: number = window.setInterval(recalculate, REFRESH_INTERVAL_MS);
    return (): void => {
      window.clearInterval(timer);
    };
  }, [isLive, recalculate]);

  return held !== null && held.implementationId === implementationId ? held.data : null;
}
