import { useEffect, useState } from 'react';
import {
  addedBlockNumbers,
  isCatalogPath,
  textAfter,
} from '@/features/vault/candidates/candidateExamples';
import type { CandidateExample } from '@/features/vault/candidates/candidateExamples';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import type { Operation } from '@/lib/bindings/Operation';
import { commandErrorText } from '@/lib/errors';
import { readVaultText } from '@/lib/vault';

/** Die Bibliothek legt den Baukasten unter diesem Ordner ab; Pfade der Operationen sind relativ dazu. */
const DESIGN_DIR = '_vault/design';

interface Examples {
  candidateId: number;
  examples: CandidateExample[];
  /** Eine Katalog-Datei ließ sich nicht lesen; die Beispiele dieser Datei fehlen. */
  error: string | null;
}

async function examplesOf(
  path: string,
  operations: readonly Operation[],
): Promise<CandidateExample[]> {
  const library = `${DESIGN_DIR}/${path}`;
  let existing = '';
  // Eine neue Datei gibt es noch nicht; jeder andere Fehler gilt als Fehler.
  if (operations[0]?.art !== 'neu') {
    existing = (await readVaultText(library)).text;
  }
  const after: string = textAfter(existing, operations);
  return addedBlockNumbers(existing, after).map((block: number): CandidateExample => ({
    path: library,
    block,
  }));
}

/** Welche neuen `html`-Blöcke welcher Katalog-Datei ein offener Vorschlag mitbringt. Leer bei
 *  Vorschlägen, die keinen Katalog berühren oder nicht mehr offen sind. */
export function useCandidateExamples(candidate: DesignCandidate): {
  examples: CandidateExample[];
  error: string | null;
} {
  const [loaded, setLoaded] = useState<Examples | null>(null);
  const { id, status, operations } = candidate;

  useEffect(() => {
    if (status !== 'offen') {
      return undefined;
    }
    let isActive = true;
    const paths: string[] = [
      ...new Set(
        operations
          .map((operation: Operation) => operation.pfad)
          .filter((path: string) => isCatalogPath(path)),
      ),
    ];
    Promise.all(
      paths.map((path: string) =>
        examplesOf(
          path,
          operations.filter((operation: Operation) => operation.pfad === path),
        ),
      ),
    )
      .then((lists: CandidateExample[][]) => {
        if (isActive) {
          setLoaded({ candidateId: id, examples: lists.flat(), error: null });
        }
      })
      .catch((reason: unknown) => {
        console.error('Beispiele des Vorschlags nicht berechnet', reason);
        if (isActive) {
          setLoaded({
            candidateId: id,
            examples: [],
            error: `Beispiele nicht berechenbar: ${commandErrorText(reason)}`,
          });
        }
      });
    return (): void => {
      isActive = false;
    };
  }, [id, status, operations]);

  if (status !== 'offen' || loaded?.candidateId !== id) {
    return { examples: [], error: null };
  }
  return { examples: loaded.examples, error: loaded.error };
}
