import { useEffect } from 'react';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import {
  getDesignCandidate,
  listDesignCandidates,
  onDesignCandidatesChanged,
} from '@/lib/designCandidates';
import { commandErrorText } from '@/lib/errors';
import { useLibraryStore } from '@/stores/library';

/** Offene Vorschläge tragen ihre Prüfung; die Liste liefert sie nicht mit. */
async function loadWithChecks(): Promise<DesignCandidate[]> {
  const listed: DesignCandidate[] = await listDesignCandidates();
  return Promise.all(
    listed.map((candidate: DesignCandidate): Promise<DesignCandidate> =>
      candidate.status === 'offen' ? getDesignCandidate(candidate.id) : Promise.resolve(candidate),
    ),
  );
}

/** Hält `candidates` im Store aktuell: einmal laden, dann jedem Ereignis `design://candidates`
 *  folgen. Läuft in der Seitenleiste, damit der Punkt am Knopf auch ohne offene Bibliothek stimmt. */
export function useDesignCandidates(): void {
  const setCandidates = useLibraryStore((state) => state.setCandidates);
  const setCandidatesError = useLibraryStore((state) => state.setCandidatesError);

  useEffect(() => {
    let isActive = true;
    // Nur die zuletzt gestartete Abfrage gilt: eine langsame ältere überschriebe sonst den Stand.
    let latest = 0;

    function reload(): void {
      latest += 1;
      const mine: number = latest;
      loadWithChecks()
        .then((candidates: DesignCandidate[]) => {
          if (isActive && mine === latest) {
            setCandidates(candidates);
          }
        })
        .catch((reason: unknown) => {
          console.error('Design-Vorschläge nicht geladen', reason);
          if (isActive && mine === latest) {
            setCandidatesError(`Vorschläge nicht ladbar: ${commandErrorText(reason)}`);
          }
        });
    }

    // Erst abonnieren, dann laden: ein Ereignis dazwischen geht sonst verloren.
    const unlisten = onDesignCandidatesChanged(reload);
    unlisten.then(reload, (reason: unknown) => {
      console.error('Vorschlags-Ereignisse nicht abonnierbar', reason);
      if (isActive) {
        setCandidatesError(
          `Vorschläge werden nicht mehr aktualisiert: ${commandErrorText(reason)}`,
        );
      }
    });
    return (): void => {
      isActive = false;
      unlisten.then(
        (stop: () => void) => {
          stop();
        },
        () => undefined,
      );
    };
  }, [setCandidates, setCandidatesError]);
}
