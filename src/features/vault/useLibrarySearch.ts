import { useEffect, useState } from 'react';
import type { VaultSearchResult } from '@/lib/bindings/VaultSearchResult';
import { commandErrorText } from '@/lib/errors';
import { findInVault } from '@/lib/vault';

const DEBOUNCE_MS = 200;
/** Der Suchindex findet erst ab dieser Länge sinnvoll im Inhalt. */
const CONTENT_MIN_CHARS = 3;
const CONTENT_LIMIT = 200;

const NO_HITS: ReadonlyMap<string, number> = new Map();

interface Answer {
  /** Begriff und Stand, zu denen die Antwort gehört. */
  requestKey: string;
  text: string;
  hits: ReadonlyMap<string, number>;
  isScanning: boolean;
  error: string | null;
}

export interface LibrarySearch {
  /** Pfad → Zeile der Fundstelle im Inhalt. */
  contentHits: ReadonlyMap<string, number>;
  /** Die Antwort zum aktuellen Begriff steht noch aus. */
  isPending: boolean;
  isScanning: boolean;
  error: string | null;
}

/** Sucht den Begriff des Suchfelds im Inhalt der Bibliothek, entprellt. `revision` ändert sich mit
 *  jedem Abgleich und stößt die Suche neu an. */
export function useLibrarySearch(filter: string, revision: string): LibrarySearch {
  const [answer, setAnswer] = useState<Answer | null>(null);
  const text: string = filter.trim();
  const isContentSearch: boolean = text.length >= CONTENT_MIN_CHARS;
  const requestKey = `${revision}|${text}`;

  useEffect(() => {
    if (!isContentSearch) {
      return undefined;
    }
    const controller = new AbortController();
    const timer = window.setTimeout((): void => {
      findInVault({
        text,
        kind: null,
        tags: [],
        under: null,
        limit: CONTENT_LIMIT,
        anyTerm: false,
      })
        .then((result: VaultSearchResult) => {
          if (!controller.signal.aborted) {
            setAnswer({
              requestKey,
              text,
              hits: new Map(result.hits.map((hit): [string, number] => [hit.file, hit.line])),
              isScanning: result.isScanning,
              error: null,
            });
          }
        })
        .catch((reason: unknown) => {
          console.error('Suche in der Bibliothek fehlgeschlagen', reason);
          if (!controller.signal.aborted) {
            setAnswer({
              requestKey,
              text,
              hits: NO_HITS,
              isScanning: false,
              error: `Die Suche im Inhalt ist fehlgeschlagen: ${commandErrorText(reason)}`,
            });
          }
        });
    }, DEBOUNCE_MS);
    return (): void => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [isContentSearch, text, requestKey]);

  if (!isContentSearch || answer === null) {
    return { contentHits: NO_HITS, isPending: isContentSearch, isScanning: false, error: null };
  }
  // Treffer eines anderen Begriffs gelten nicht; nach einem Abgleich bleiben sie bis zur neuen Antwort.
  const isSameText: boolean = answer.text === text;
  return {
    contentHits: isSameText ? answer.hits : NO_HITS,
    isPending: !isSameText,
    isScanning: isSameText && answer.isScanning,
    error: isSameText ? answer.error : null,
  };
}
