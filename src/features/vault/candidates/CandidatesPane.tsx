import { useMemo } from 'react';
import type { ReactElement } from 'react';
import { CandidateList } from '@/features/vault/candidates/CandidateList';
import {
  CANDIDATES_HEADING,
  EMPTY_DONE,
  EMPTY_OPEN,
  FILTER_DONE,
  FILTER_OPEN,
} from '@/features/vault/candidates/candidateTexts';
import { CandidateView } from '@/features/vault/candidates/CandidateView';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import { useLibraryStore } from '@/stores/library';
import type { CandidateFilter } from '@/stores/library';
import './CandidatesPane.css';

const FILTERS: readonly { value: CandidateFilter; label: string }[] = [
  { value: 'offen', label: FILTER_OPEN },
  { value: 'erledigt', label: FILTER_DONE },
];

function byDecision(first: DesignCandidate, second: DesignCandidate): number {
  return (second.decidedAt ?? second.createdAt) - (first.decidedAt ?? first.createdAt);
}

/** Die Ansicht hinter dem Baum-Eintrag „Vorschläge“: Liste mit Umschalter „Offen“ / „Erledigt“,
 *  nach einem Klick der Vorschlag selbst. */
export function CandidatesPane(): ReactElement {
  const candidates: DesignCandidate[] = useLibraryStore((state) => state.candidates);
  const error: string | null = useLibraryStore((state) => state.candidatesError);
  const filter: CandidateFilter = useLibraryStore((state) => state.candidateFilter);
  const selected: number | null = useLibraryStore((state) => state.selectedCandidate);
  const setFilter = useLibraryStore((state) => state.setCandidateFilter);
  const select = useLibraryStore((state) => state.selectCandidate);
  const showTree = useLibraryStore((state) => state.showTree);

  const shown: DesignCandidate[] = useMemo(() => {
    if (filter === 'offen') {
      return candidates.filter((candidate: DesignCandidate) => candidate.status === 'offen');
    }
    return candidates
      .filter((candidate: DesignCandidate) => candidate.status !== 'offen')
      .sort(byDecision);
  }, [candidates, filter]);

  const current: DesignCandidate | null =
    selected === null
      ? null
      : (candidates.find((candidate: DesignCandidate) => candidate.id === selected) ?? null);

  if (current !== null) {
    return (
      <CandidateView
        candidate={current}
        onBack={(): void => {
          select(null);
        }}
      />
    );
  }
  return (
    <div className="candidates-pane">
      <button
        type="button"
        className="library__button library__button--small library__back"
        onClick={showTree}
      >
        ← Bibliothek
      </button>
      <h2 className="library__heading">{CANDIDATES_HEADING}</h2>
      <div className="candidates-pane__filter" role="group" aria-label="Welche Vorschläge">
        {FILTERS.map(({ value, label }) => (
          <button
            key={value}
            type="button"
            className={`candidates-pane__tab${filter === value ? ' candidates-pane__tab--on' : ''}`}
            aria-pressed={filter === value}
            onClick={(): void => {
              setFilter(value);
            }}
          >
            {label}
          </button>
        ))}
      </div>
      {error !== null && (
        <p className="candidates-pane__error" role="alert">
          {error}
        </p>
      )}
      <CandidateList
        candidates={shown}
        emptyText={filter === 'offen' ? EMPTY_OPEN : EMPTY_DONE}
        onSelect={select}
      />
    </div>
  );
}
