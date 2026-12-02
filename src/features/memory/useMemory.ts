import { useEffect, useState } from 'react';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import { loadMemory, memorySeverityOf, onMemoryChanged } from '@/lib/memory';
import { useMemoryStore } from '@/stores/memory';

/** Der letzte Speicher-Messwert: beim Einhängen geladen, danach bei jedem `memory://changed`.
 *  `null`, solange nichts geladen ist oder die Messung nicht möglich ist. Mit `isActive = false`
 *  bleibt der Hook ohne Abo und ohne Aufruf. Verlässt der Wert die Stufe Rot, kommt die
 *  ausgeblendete Warnleiste für das nächste Mal wieder. */
export function useMemory(isActive: boolean): MemorySnapshot | null {
  const [snapshot, setSnapshot] = useState<MemorySnapshot | null>(null);

  useEffect(() => {
    if (!isActive) {
      return undefined;
    }
    const controller = new AbortController();
    let unlisten: UnlistenFn | null = null;

    function accept(measured: MemorySnapshot): void {
      if (controller.signal.aborted) {
        return;
      }
      if (memorySeverityOf(measured.percent) !== 'critical') {
        useMemoryStore.getState().resetAlert();
      }
      setSnapshot(measured);
    }

    // Erst abonnieren, dann laden: eine Änderung dazwischen ginge sonst verloren.
    onMemoryChanged(accept)
      .then((stop: UnlistenFn) => {
        if (controller.signal.aborted) {
          stop();
          return;
        }
        unlisten = stop;
        loadMemory()
          .then((loaded: MemorySnapshot | null) => {
            if (loaded !== null) {
              accept(loaded);
            }
          })
          .catch((reason: unknown) => {
            console.error('Speicher nicht ladbar', reason);
          });
      })
      .catch((reason: unknown) => {
        console.error('Speicher-Ereignisse nicht abonnierbar', reason);
      });

    return (): void => {
      controller.abort();
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, [isActive]);

  return isActive ? snapshot : null;
}
