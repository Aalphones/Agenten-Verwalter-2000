import type { ReactElement } from 'react';
import { kindLabel, misfits, statusText } from '@/features/vault/candidates/candidateTexts';
import { useProjectNames } from '@/features/vault/candidates/useProjectNames';
import { changedText } from '@/features/vault/libraryTexts';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import './CandidateList.css';

interface CandidateListProps {
  candidates: readonly DesignCandidate[];
  /** Text, wenn die Liste leer ist. */
  emptyText: string;
  onSelect: (id: number) => void;
}

/** Eine Zeile je Vorschlag: Art, Titel, Vorhaben, Alter und Stand. */
export function CandidateList({
  candidates,
  emptyText,
  onSelect,
}: CandidateListProps): ReactElement {
  const projectNames: ReadonlyMap<string, string> = useProjectNames();
  const now = new Date();

  if (candidates.length === 0) {
    return <p className="candidate-list__empty">{emptyText}</p>;
  }
  return (
    <ul className="candidate-list">
      {candidates.map((candidate: DesignCandidate) => {
        const isMisfit: boolean = candidate.status === 'offen' && misfits(candidate).length > 0;
        return (
          <li key={candidate.id}>
            <button
              type="button"
              className="candidate-list__row"
              onClick={(): void => {
                onSelect(candidate.id);
              }}
            >
              <span className="candidate-list__kind">{kindLabel(candidate.kind)}</span>
              <span className="candidate-list__title">{candidate.title}</span>
              <span
                className={`candidate-list__status${isMisfit ? ' candidate-list__status--misfit' : ''}`}
              >
                {statusText(candidate, now)}
              </span>
              <span className="candidate-list__meta">
                {projectNames.get(candidate.projectId) ?? 'Vorhaben'} ·{' '}
                {changedText(candidate.createdAt, now)}
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}
