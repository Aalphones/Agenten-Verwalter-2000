import { changedText } from '@/features/vault/libraryTexts';
import type { CandidateKind } from '@/lib/bindings/CandidateKind';
import type { CandidateStatus } from '@/lib/bindings/CandidateStatus';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import type { OperationKind } from '@/lib/bindings/OperationKind';

export const CANDIDATES_TITLE = 'Vorschläge';
export const CANDIDATES_HEADING = 'Design-Vorschläge';
export const FILTER_OPEN = 'Offen';
export const FILTER_DONE = 'Erledigt';
export const EMPTY_OPEN = 'Keine offenen Vorschläge.';
export const EMPTY_DONE = 'Noch nichts übernommen, verworfen oder zurückgenommen.';
export const BACK_TO_LIST = '← Vorschläge';
export const PREVIEW_HEADING = 'Vorschau';
export const EXAMPLES_HEADING = 'Neue Beispiele';
export const OPERATIONS_HEADING = 'Änderungen im Text';
export const REASON_HEADING = 'Begründung';
export const NO_PREVIEW = 'Dieser Vorschlag hat keine Vorschau.';
export const PREVIEW_ENDED =
  'Der Vorschlag ist nicht mehr offen; die Vorschau zeigt den Stand der Bibliothek.';
export const APPLY = 'Übernehmen';
export const REJECT = 'Verwerfen';
export const REVERT = 'Zurücknehmen';
export const APPLY_HINT =
  'Schreibt die Dateien in die Bibliothek; Zurücknehmen geht, solange niemand sie seitdem geändert hat.';
export const REJECT_HINT = 'Löscht den Vorschlag, die Bibliothek bleibt unverändert.';
export const REVERT_HINT =
  'Stellt die Dateien so wieder her, wie sie vor der Übernahme waren; geht nur, solange niemand sie seitdem geändert hat.';
export const FITS = 'passt';
export const FITS_NOT = 'passt nicht mehr';

const KIND_LABELS: Record<CandidateKind, string> = {
  bauteil: 'Bauteil',
  regel: 'Regel',
  muster: 'Muster',
  grundsatz: 'Grundsatz',
};

const STATUS_LABELS: Record<CandidateStatus, string> = {
  offen: 'offen',
  uebernommen: 'übernommen',
  verworfen: 'verworfen',
  zurueckgenommen: 'zurückgenommen',
};

const OPERATION_LABELS: Record<OperationKind, string> = {
  neu: 'neue Datei',
  ersetzen: 'ersetzen',
  anhaengen: 'anhängen',
};

export function kindLabel(kind: CandidateKind): string {
  return KIND_LABELS[kind];
}

export function operationLabel(kind: OperationKind): string {
  return OPERATION_LABELS[kind];
}

export function openCountText(openCount: number): string {
  return openCount > 0 ? `${CANDIDATES_TITLE} (${String(openCount)} offen)` : CANDIDATES_TITLE;
}

/** Die Dateien, die der heutige Stand der Bibliothek nicht mehr zulässt, mit dem Grund. */
export function misfits(candidate: DesignCandidate): string[] {
  return candidate.checks.flatMap((check, index: number): string[] => {
    if (check.ok) {
      return [];
    }
    const path: string = candidate.operations[index]?.pfad ?? '';
    return [path === '' ? check.message : `${path}: ${check.message}`];
  });
}

/** „passt“ oder „passt nicht mehr“ bei offenen, sonst der Stand samt Datum. */
export function statusText(candidate: DesignCandidate, now: Date): string {
  if (candidate.status === 'offen') {
    return misfits(candidate).length > 0 ? FITS_NOT : FITS;
  }
  const label: string = STATUS_LABELS[candidate.status];
  return candidate.decidedAt === null ? label : `${label} ${changedText(candidate.decidedAt, now)}`;
}
