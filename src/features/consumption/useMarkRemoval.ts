import { useCallback, useEffect, useRef, useState } from 'react';
import { removeConsumptionMark } from '@/lib/consumption';
import { MARKS_UNDO_MS } from './compareTexts';

export interface MarkRemoval {
  /** ID der Marke, die entfernt wird und ausgeblendet bleibt; `null`, wenn keine ansteht. */
  pendingId: number | null;
  /** `true`, solange die Rückgängig-Frist läuft. */
  canUndo: boolean;
  request: (id: number) => void;
  undo: () => void;
}

/**
 * Entfernt eine Marke erst nach der Rückgängig-Frist. Eine zweite Anfrage und das Verlassen der Ansicht
 * schließen die erste sofort ab, damit keine Entfernung verloren geht.
 */
export function useMarkRemoval(onRemoved: () => void): MarkRemoval {
  const [pendingId, setPendingId] = useState<number | null>(null);
  const [canUndo, setCanUndo] = useState<boolean>(false);
  const timerRef = useRef<number | null>(null);
  const idRef = useRef<number | null>(null);
  const onRemovedRef = useRef<() => void>(onRemoved);

  useEffect((): void => {
    onRemovedRef.current = onRemoved;
  });

  const commit = useCallback((): void => {
    const id: number | null = idRef.current;
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    idRef.current = null;
    if (id === null) {
      return;
    }
    removeConsumptionMark(id)
      .then((): void => {
        onRemovedRef.current();
      })
      .catch((reason: unknown): void => {
        console.error('Marke nicht entfernt', reason);
        onRemovedRef.current();
      });
  }, []);

  const request = useCallback(
    (id: number): void => {
      commit();
      idRef.current = id;
      setPendingId(id);
      setCanUndo(true);
      timerRef.current = window.setTimeout((): void => {
        commit();
        setCanUndo(false);
      }, MARKS_UNDO_MS);
    },
    [commit],
  );

  const undo = useCallback((): void => {
    if (timerRef.current !== null) {
      window.clearTimeout(timerRef.current);
      timerRef.current = null;
    }
    idRef.current = null;
    setPendingId(null);
    setCanUndo(false);
  }, []);

  useEffect((): (() => void) => commit, [commit]);

  return { pendingId, canUndo, request, undo };
}
