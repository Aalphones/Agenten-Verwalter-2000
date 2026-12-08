import type { ReactElement } from 'react';
import { useState } from 'react';
import { ToolIoDetail } from '@/features/chat/ToolDetail';
import { useStickToBottom } from '@/features/background/useStickToBottom';
import { showsResult, trailSteps } from '@/features/chat/subagentTrailContent';
import type { BackgroundItem } from '@/lib/bindings/BackgroundItem';
import type { SubagentStep } from '@/lib/bindings/SubagentStep';

const RESULT_PENDING = 'Ergebnis folgt, sobald der Subagent fertig ist.';
const STOPPED_ON_REQUEST = 'Beendet auf Wunsch.';

interface SubagentTrailProps {
  sessionId: string;
  item: BackgroundItem;
}

/** Texte und Werkzeugaufrufe eines Subagenten in ihrer Reihenfolge, darunter Ergebnis oder Stand. */
export function SubagentTrail({ item, sessionId }: SubagentTrailProps): ReactElement {
  const [open, setOpen] = useState<Set<string>>(new Set());
  const isRunning: boolean = item.state === 'running';
  const { scrollRef, handleScroll } = useStickToBottom(item.steps, isRunning);

  function renderStep(step: SubagentStep, index: number): ReactElement {
    if (step.text !== null) {
      return (
        <p key={index} className="background-detail__text">
          {step.text}
        </p>
      );
    }
    const id = step.toolUseId;
    if (id) {
      const expanded = open.has(id);
      return (
        <div key={id} className="background-detail__step">
          <button
            type="button"
            aria-expanded={expanded}
            title="Eingabe und Ausgabe dieses Aufrufs ein-/ausblenden"
            onClick={() => {
              setOpen((previous) => {
                const next = new Set(previous);
                if (next.has(id)) next.delete(id);
                else next.add(id);
                return next;
              });
            }}
          >
            <span aria-hidden="true">{expanded ? '▾' : '▸'}</span> {step.tool} {step.target}
          </button>
          {expanded && (
            <ToolIoDetail
              sessionId={sessionId}
              toolUseId={id}
              toolName={step.tool}
              isRunning={isRunning && !step.finished}
              reloadKey={[item.state, step.finished].join('-')}
            />
          )}
        </div>
      );
    }
    return (
      <div key={index} className="background-detail__step">
        ⎿ {step.tool}
        {'  '}
        {step.target}
      </div>
    );
  }

  return (
    <div ref={scrollRef} className="background-detail__trail" onScroll={handleScroll}>
      {trailSteps(item).map(renderStep)}
      {showsResult(item) && (
        <>
          <h4 className="background-detail__result-label">Ergebnis</h4>
          <div className="background-detail__result">{item.result}</div>
        </>
      )}
      {isRunning && <p className="background-detail__hint">{RESULT_PENDING}</p>}
      {item.state === 'stopped' && <p className="background-detail__hint">{STOPPED_ON_REQUEST}</p>}
    </div>
  );
}
