import { useCallback } from 'react';
import type { StationView } from '@/lib/bindings/StationView';
import { useImplementationStore } from '@/stores/implementation';
import { useSessionsStore, type SessionView } from '@/stores/sessions';

/** Öffnet eine Station: mit Session deren Session, sonst die Umsetzung mit der Karte der Station vorn. */
export function useOpenStation(): (
  implementationId: string,
  station: StationView,
  sessionView?: SessionView,
) => void {
  const selectSession = useSessionsStore((state) => state.selectSession);
  const showSessionView = useSessionsStore((state) => state.showView);
  const selectImplementation = useSessionsStore((state) => state.selectImplementation);
  const setFocused = useImplementationStore((state) => state.setFocused);

  return useCallback(
    (implementationId: string, station: StationView, sessionView?: SessionView): void => {
      if (station.sessionId !== null) {
        selectSession(station.sessionId);
        if (sessionView !== undefined) {
          showSessionView(sessionView);
        }
        return;
      }
      setFocused(implementationId, station.id);
      selectImplementation(implementationId);
    },
    [selectSession, showSessionView, selectImplementation, setFocused],
  );
}
