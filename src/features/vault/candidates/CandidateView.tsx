import type { ReactElement } from 'react';
import { CandidateActions } from '@/features/vault/candidates/CandidateActions';
import type { CandidateExample } from '@/features/vault/candidates/candidateExamples';
import {
  BACK_TO_LIST,
  EXAMPLES_HEADING,
  NO_PREVIEW,
  OPERATIONS_HEADING,
  PREVIEW_ENDED,
  PREVIEW_HEADING,
  REASON_HEADING,
  kindLabel,
  operationLabel,
  statusText,
} from '@/features/vault/candidates/candidateTexts';
import { useCandidateExamples } from '@/features/vault/candidates/useCandidateExamples';
import { LibraryExampleFrame } from '@/features/vault/LibraryExampleFrame';
import { LibraryPreviewFrame } from '@/features/vault/LibraryPreviewFrame';
import { previewModeOf } from '@/features/vault/libraryPaths';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import type { Operation } from '@/lib/bindings/Operation';
import './CandidateView.css';

const DESIGN_DIR = '_vault/design';

interface CandidateViewProps {
  candidate: DesignCandidate;
  onBack: () => void;
}

function renderOperation(operation: Operation, index: number): ReactElement {
  return (
    <li key={`${operation.pfad}|${String(index)}`} className="candidate-view__operation">
      <p className="candidate-view__operation-head">
        <code>{operation.pfad}</code> · {operationLabel(operation.art)}
      </p>
      {operation.alt !== null && (
        <>
          <p className="candidate-view__label">Alt</p>
          <pre className="candidate-view__code">{operation.alt}</pre>
          <p className="candidate-view__label">Neu</p>
        </>
      )}
      <pre className="candidate-view__code">{operation.text}</pre>
    </li>
  );
}

/** Ein Vorschlag: gerenderte Vorschau zuerst, dann neue Beispiele, die Begründung und der Text der
 *  Änderungen eingeklappt, darunter die Knöpfe. */
export function CandidateView({ candidate, onBack }: CandidateViewProps): ReactElement {
  const { examples, error: examplesError } = useCandidateExamples(candidate);
  const previewPath: string | null =
    candidate.previewPath === null ? null : `${DESIGN_DIR}/${candidate.previewPath}`;
  const isOpen: boolean = candidate.status === 'offen';

  function renderPreview(): ReactElement {
    if (previewPath === null) {
      return <p className="candidate-view__note">{NO_PREVIEW}</p>;
    }
    return (
      <>
        {!isOpen && <p className="candidate-view__note">{PREVIEW_ENDED}</p>}
        <div className="candidate-view__preview">
          <LibraryPreviewFrame
            path={previewPath}
            mode={previewModeOf(previewPath) ?? 'page'}
            stamp={candidate.decidedAt ?? 0}
            revision={candidate.status}
            candidate={candidate.id}
          />
        </div>
      </>
    );
  }

  return (
    <article className="candidate-view">
      <button
        type="button"
        className="library__button library__button--small candidate-view__back"
        onClick={onBack}
      >
        {BACK_TO_LIST}
      </button>
      <header className="candidate-view__head">
        <h2 className="candidate-view__title">{candidate.title}</h2>
        <p className="candidate-view__meta">
          {kindLabel(candidate.kind)} · {statusText(candidate, new Date())}
        </p>
      </header>
      <CandidateActions candidate={candidate} />
      {candidate.resultText !== null && candidate.resultText !== '' && (
        <p className="candidate-view__result">{candidate.resultText}</p>
      )}
      <h3 className="library__heading">{PREVIEW_HEADING}</h3>
      {renderPreview()}
      {examples.length > 0 && (
        <>
          <h3 className="library__heading">{EXAMPLES_HEADING}</h3>
          {examples.map((example: CandidateExample) => (
            <LibraryExampleFrame
              key={`${example.path}|${String(example.block)}`}
              path={example.path}
              block={example.block}
              candidate={candidate.id}
            />
          ))}
        </>
      )}
      {examplesError !== null && (
        <p className="candidate-view__note candidate-view__note--error" role="alert">
          {examplesError}
        </p>
      )}
      <h3 className="library__heading">{REASON_HEADING}</h3>
      <p className="candidate-view__reason">{candidate.reason}</p>
      <details className="candidate-view__operations">
        <summary>
          {OPERATIONS_HEADING} ({String(candidate.operations.length)})
        </summary>
        <ul>{candidate.operations.map(renderOperation)}</ul>
      </details>
    </article>
  );
}
