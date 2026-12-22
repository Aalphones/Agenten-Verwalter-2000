import { useEffect } from 'react';
import { reportUiStall } from '@/lib/diagnostics';

const TICK_MILLIS = 1000;
/** Ab dieser Verspätung eines Schlags gilt die Anzeige als stehengeblieben. */
const STALL_MILLIS = 2000;

/** Misst, um wie viel ein Zeitgeber im Takt von einer Sekunde zu spät kommt, und meldet Stillstände dem
 *  Diagnose-Protokoll. Ein verdecktes Fenster drosselt Zeitgeber von selbst; deshalb zählt nur, was bei
 *  zwei aufeinanderfolgenden Schlägen sichtbar war. */
export function useUiStallReport(): void {
  useEffect(() => {
    let lastTick: number = performance.now();
    let wasVisible: boolean = document.visibilityState === 'visible';
    const timer: number = window.setInterval((): void => {
      const now: number = performance.now();
      const isVisible: boolean = document.visibilityState === 'visible';
      const lateBy: number = now - lastTick - TICK_MILLIS;
      if (lateBy >= STALL_MILLIS && wasVisible && isVisible) {
        reportUiStall(lateBy, document.hasFocus());
      }
      lastTick = now;
      wasVisible = isVisible;
    }, TICK_MILLIS);
    return (): void => {
      window.clearInterval(timer);
    };
  }, []);
}
