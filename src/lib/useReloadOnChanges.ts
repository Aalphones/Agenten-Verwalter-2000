import { useEffect } from 'react';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { ChangesChangedEvent } from '@/lib/bindings/ChangesChangedEvent';
import { onChangesChanged } from '@/lib/changes';

/** Fängt Änderungen ohne Signal, etwa von Hand im Ordner. */
const FALLBACK_INTERVAL_MS = 60_000;

/** Ruhe nach dem letzten Signal, bevor geladen wird: mehrere Werkzeuge in Folge lösen ein Laden aus. */
const CHANGE_SETTLE_MS = 1500;

export interface ReloadOnChangesOptions {
  /** Das Vorhaben der Session; `null`: kein Signal abonnieren. */
  projectId: string | null;
  /** Nur eine sichtbare Ansicht lädt von selbst; beim Sichtbarwerden lädt der Aufrufer. */
  isVisible: boolean;
  /** Der Rückfall-Takt; überspringt, solange eine Abfrage läuft. */
  load: () => void;
  /** Nach einem Signal: liest sofort neu, eine laufende, ältere Abfrage verfällt. */
  reload: () => void;
}

/** Stößt das Laden von Changes oder Git-Zustand an, solange die Ansicht sichtbar ist: 1,5 s nach dem letzten
 *  `changes://changed` des Vorhabens und alle 60 s als Rückfall für Änderungen ohne Signal (ADR 097). */
export function useReloadOnChanges({
  projectId,
  isVisible,
  load,
  reload,
}: ReloadOnChangesOptions): void {
  useEffect(() => {
    if (!isVisible) {
      return undefined;
    }
    const timer: number = window.setInterval(load, FALLBACK_INTERVAL_MS);
    return (): void => {
      window.clearInterval(timer);
    };
  }, [isVisible, load]);

  useEffect(() => {
    if (!isVisible || projectId === null) {
      return undefined;
    }
    const controller = new AbortController();
    let settleTimer: number | undefined;
    let unlisten: UnlistenFn | null = null;

    onChangesChanged((event: ChangesChangedEvent) => {
      if (event.projectId !== projectId) {
        return;
      }
      window.clearTimeout(settleTimer);
      settleTimer = window.setTimeout(reload, CHANGE_SETTLE_MS);
    })
      .then((stop: UnlistenFn) => {
        if (controller.signal.aborted) {
          stop();
          return;
        }
        unlisten = stop;
      })
      .catch((reason: unknown) => {
        console.error('Changes-Ereignisse nicht abonnierbar', reason);
      });

    return (): void => {
      controller.abort();
      window.clearTimeout(settleTimer);
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, [projectId, isVisible, reload]);
}
