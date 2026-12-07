import { useState } from 'react';
import type { ReactElement } from 'react';
import {
  APPLY,
  APPLY_HINT,
  REJECT,
  REJECT_HINT,
  REVERT,
  REVERT_HINT,
  misfits,
} from '@/features/vault/candidates/candidateTexts';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import {
  applyDesignCandidate,
  rejectDesignCandidate,
  revertDesignCandidate,
} from '@/lib/designCandidates';
import { commandErrorText } from '@/lib/errors';
import { useLibraryStore } from '@/stores/library';
import './CandidateActions.css';

interface CandidateActionsProps {
  candidate: DesignCandidate;
}

interface HintProps {
  text: string;
}

/** Das ⓘ hinter einem Knopf; der Text steht als Tooltip und für Bildschirmleser. */
function Hint({ text }: HintProps): ReactElement {
  return (
    <span className="candidate-actions__hint" title={text} role="img" aria-label={text}>
      <svg
        width="13"
        height="13"
        viewBox="0 0 14 14"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
        strokeLinecap="round"
        aria-hidden="true"
      >
        <circle cx="7" cy="7" r="5.5" />
        <path d="M7 6.4v3.4" />
        <circle cx="7" cy="4.3" r="0.5" fill="currentColor" />
      </svg>
    </span>
  );
}

/** Übernehmen, Verwerfen und Zurücknehmen mit dem Fehlersatz darunter. */
export function CandidateActions({ candidate }: CandidateActionsProps): ReactElement {
  const replaceCandidate = useLibraryStore((state) => state.replaceCandidate);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const misfitFiles: string[] = misfits(candidate);

  function run(label: string, action: (id: number) => Promise<DesignCandidate>): void {
    setBusy(label);
    setError(null);
    action(candidate.id)
      .then((changed: DesignCandidate) => {
        replaceCandidate(changed);
        setBusy(null);
      })
      .catch((reason: unknown) => {
        console.error(`${label} gescheitert`, reason);
        setError(`${label} ist gescheitert: ${commandErrorText(reason)}`);
        setBusy(null);
      });
  }

  function renderButtons(): ReactElement | null {
    if (candidate.status === 'offen') {
      return (
        <>
          <button
            type="button"
            className="library__button library__button--primary"
            disabled={busy !== null || misfitFiles.length > 0}
            onClick={(): void => {
              run(APPLY, applyDesignCandidate);
            }}
          >
            {busy === APPLY ? 'Übernimmt …' : APPLY}
          </button>
          <Hint text={APPLY_HINT} />
          <button
            type="button"
            className="library__button"
            disabled={busy !== null}
            onClick={(): void => {
              run(REJECT, rejectDesignCandidate);
            }}
          >
            {busy === REJECT ? 'Verwirft …' : REJECT}
          </button>
          <Hint text={REJECT_HINT} />
        </>
      );
    }
    if (candidate.status === 'uebernommen') {
      return (
        <>
          <button
            type="button"
            className="library__button"
            disabled={busy !== null}
            onClick={(): void => {
              run(REVERT, revertDesignCandidate);
            }}
          >
            {busy === REVERT ? 'Nimmt zurück …' : REVERT}
          </button>
          <Hint text={REVERT_HINT} />
        </>
      );
    }
    return null;
  }

  return (
    <div className="candidate-actions">
      <div className="candidate-actions__buttons">{renderButtons()}</div>
      {misfitFiles.length > 0 && (
        <div className="candidate-actions__misfit" role="status">
          <p>Übernehmen ist gesperrt, weil der Vorschlag nicht mehr zur Bibliothek passt:</p>
          <ul>
            {misfitFiles.map((line: string) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        </div>
      )}
      {error !== null && (
        <p className="candidate-actions__error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
