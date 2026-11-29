import type { LineEnding } from '@/lib/bindings/LineEnding';

const STORAGE_KEY = 'verwalter.library.drafts';

/** Eine ungespeicherte Fassung einer Datei der Bibliothek. */
export interface LibraryDraft {
  /** Mit `\n` als Zeilenende. */
  text: string;
  /** Hash der Datei, auf deren Stand der Entwurf aufsetzt; daran erkennt Speichern fremde Änderungen. */
  baseHash: string;
  lineEnding: LineEnding;
  bom: boolean;
}

/** Pfad relativ zur Bibliothek → Entwurf. */
export type LibraryDrafts = Readonly<Record<string, LibraryDraft>>;

function isDraft(value: unknown): value is LibraryDraft {
  if (typeof value !== 'object' || value === null) {
    return false;
  }
  const draft = value as Partial<Record<keyof LibraryDraft, unknown>>;
  return (
    typeof draft.text === 'string' &&
    typeof draft.baseHash === 'string' &&
    (draft.lineEnding === 'lf' || draft.lineEnding === 'crlf') &&
    typeof draft.bom === 'boolean'
  );
}

/** Die gemerkten Entwürfe; Unlesbares gilt als leer. */
export function readStoredDrafts(): LibraryDrafts {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
    if (typeof stored !== 'object' || stored === null) {
      return {};
    }
    return Object.fromEntries(
      Object.entries(stored).filter((entry: [string, unknown]): entry is [string, LibraryDraft] =>
        isDraft(entry[1]),
      ),
    );
  } catch (reason: unknown) {
    console.error('Entwürfe der Bibliothek nicht lesbar', reason);
    return {};
  }
}

/** `false`, wenn die Entwürfe nicht gemerkt werden konnten, etwa weil der Speicher voll ist. */
export function writeStoredDrafts(drafts: LibraryDrafts): boolean {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(drafts));
    return true;
  } catch (reason: unknown) {
    console.error('Entwürfe der Bibliothek nicht gemerkt', reason);
    return false;
  }
}
