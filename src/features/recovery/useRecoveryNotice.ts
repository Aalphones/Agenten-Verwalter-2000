import { useEffect } from 'react';
import type { RecoveryNotice } from '@/lib/bindings/RecoveryNotice';
import { takeRecoveryNotice } from '@/lib/recovery';
import { useRecoveryStore } from '@/stores/recovery';
import { useSessionsStore } from '@/stores/sessions';

/** Holt beim Start einmal den Hinweis auf einen Neuaufbau der Anzeige und wählt die Session wieder aus,
 *  die beim Ausfall zu sehen war. Gibt es sie nicht mehr, greift die übliche Auswahl der ersten Session. */
export function useRecoveryNotice(): void {
  useEffect(() => {
    takeRecoveryNotice()
      .then((notice: RecoveryNotice | null): void => {
        if (notice === null) {
          return;
        }
        useRecoveryStore.getState().setNotice(notice);
        if (notice.sessionId !== null) {
          useSessionsStore.getState().selectSession(notice.sessionId);
        }
      })
      // Ohne Hinweis fehlt nur die Leiste; der Start geht weiter.
      .catch((): void => {});
  }, []);
}
