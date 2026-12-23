import { useEffect, useState } from 'react';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { isLocalMode } from '@/lib/agentChoice';
import { loadAvailability, onAvailabilityChanged } from '@/lib/availability';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';

/** Die letzte Antwort des Core: ein neu geöffnetes Menü beginnt damit statt ohne Reiter. */
let lastAnswer: AgentAvailability | null = null;

/** Einmal in der App eingehängt: hält den Stand schon vor dem ersten Menü bereit. Nur so hat auch
 *  das erste Öffnen seine Reiter und setzt den Fokus auf den gewählten. */
export function useAvailabilityPrimer(): void {
  useEffect(() => {
    function remember(): void {
      loadAvailability(false)
        .then((answer: AgentAvailability) => {
          lastAnswer = answer;
        })
        .catch((reason: unknown) => {
          console.error('Verfügbarkeit der Betriebsarten nicht ladbar', reason);
        });
    }

    // Die Prüfung von Codex und Gemini läuft im Core beim Start noch; ihr Ergebnis meldet er als Änderung.
    const subscription: Promise<UnlistenFn> = onAvailabilityChanged(remember);
    subscription.catch((reason: unknown) => {
      console.error('Verfügbarkeits-Ereignis nicht abonnierbar', reason);
    });
    remember();

    return (): void => {
      void subscription.then((stop: UnlistenFn) => {
        stop();
      });
    };
  }, []);
}

/** Welche Betriebsarten gerade wählbar sind: beim Einhängen neu gefragt (`refresh`), danach bei
 *  jedem `availability://changed`. Vor der ersten Antwort gilt nur `currentMode` als vorhanden,
 *  damit nichts als fehlend dasteht, wonach noch niemand gefragt hat. */
export function useAgentAvailability(currentMode: OperatingMode): AgentAvailability {
  const [availability, setAvailability] = useState<AgentAvailability | null>(lastAnswer);

  useEffect(() => {
    const controller = new AbortController();
    let unlisten: UnlistenFn | null = null;

    function load(refresh: boolean): void {
      loadAvailability(refresh)
        .then((answer: AgentAvailability) => {
          lastAnswer = answer;
          if (!controller.signal.aborted) {
            setAvailability(answer);
          }
        })
        .catch((reason: unknown) => {
          console.error('Verfügbarkeit der Betriebsarten nicht ladbar', reason);
        });
    }

    onAvailabilityChanged((): void => {
      load(false);
    })
      .then((stop: UnlistenFn) => {
        if (controller.signal.aborted) {
          stop();
          return;
        }
        unlisten = stop;
      })
      .catch((reason: unknown) => {
        console.error('Verfügbarkeits-Ereignis nicht abonnierbar', reason);
      });
    load(true);

    return (): void => {
      controller.abort();
      if (unlisten !== null) {
        unlisten();
      }
    };
  }, []);

  return (
    availability ?? {
      codex: currentMode === 'codex',
      local: isLocalMode(currentMode),
      gemini: currentMode === 'gemini',
      geminiInstalled: currentMode === 'gemini',
    }
  );
}
