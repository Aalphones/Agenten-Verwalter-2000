import { useId, useState } from 'react';
import type { KeyboardEvent, ReactElement, SyntheticEvent } from 'react';
import { Markdown } from '@/components/Markdown';
import {
  DETAIL_LOADING,
  ORDER_EMPTY,
  ORDER_HEADING,
  ORDER_READ_LABEL,
  ORDER_SKILL_LABEL,
  ORDER_TAB_ORDER_LABEL,
  ORDER_TAB_PROMPT_LABEL,
  ORDER_TAB_PROMPT_TITLE,
  ORDER_TABS_LABEL,
  ORDER_WAVE_LABEL,
  orderSummary,
  PROMPT_PREVIEW_NOTE,
  promptLengthText,
} from '@/features/implementation/implementationTexts';
import { useStationDetail } from '@/features/implementation/useStationDetail';
import type { StationDetailState } from '@/features/implementation/useStationDetail';
import type { PhaseView } from '@/lib/bindings/PhaseView';
import type { StationView } from '@/lib/bindings/StationView';
import './StationOrder.css';

type OrderTab = 'order' | 'prompt';

interface StationOrderProps {
  implementationId: string;
  phase: PhaseView;
  station: StationView;
}

/** Der Block „Auftrag“ der großen Karte: Kurzfassung, Metazeile und der Aufklapper mit vollem Auftrag und
 *  Startprompt. Der Startprompt wird erst beim ersten Aufklappen geladen; ein Wechsel der Station setzt
 *  den Block zurück (die Karte gibt `station.id` als Schlüssel). */
export function StationOrder({
  implementationId,
  phase,
  station,
}: StationOrderProps): ReactElement {
  const [isOpened, setOpened] = useState<boolean>(false);
  const [tab, setTab] = useState<OrderTab>('order');
  const idBase: string = useId();
  // Mit dem Start tritt die gesendete Nachricht an die Stelle der Vorschau.
  const detail: StationDetailState = useStationDetail(
    implementationId,
    station.id,
    station.sessionId ?? '',
    isOpened,
  );
  const summary: string = orderSummary(phase, station);
  const hasMeta: boolean = station.skill !== null || phase.wave !== null;

  function handleToggle(event: SyntheticEvent<HTMLDetailsElement>): void {
    if (event.currentTarget.open) {
      setOpened(true);
    }
  }

  function renderMeta(): ReactElement | null {
    if (!hasMeta) {
      return null;
    }
    return (
      <p className="station-order__meta">
        {station.skill !== null && (
          <span>
            {ORDER_SKILL_LABEL} <b className="station-order__mono">{station.skill}</b>
          </span>
        )}
        {phase.wave !== null && (
          <span>
            {ORDER_WAVE_LABEL} <b>{String(phase.wave)}</b>
          </span>
        )}
      </p>
    );
  }

  function renderPrompt(): ReactElement {
    if (detail.error !== null) {
      return <p className="station-order__note">{detail.error}</p>;
    }
    if (detail.detail === null) {
      return <p className="station-order__note">{DETAIL_LOADING}</p>;
    }
    return (
      <>
        {detail.detail.promptIsPreview && (
          <p className="station-order__note">{PROMPT_PREVIEW_NOTE}</p>
        )}
        <pre className="station-order__prompt">{detail.detail.prompt}</pre>
      </>
    );
  }

  function renderPanel(): ReactElement {
    if (tab === 'prompt') {
      return (
        <div
          className="station-order__panel"
          role="tabpanel"
          id={`${idBase}-prompt`}
          aria-labelledby={`${idBase}-tab-prompt`}
        >
          {renderPrompt()}
        </div>
      );
    }
    return (
      <div
        className="station-order__panel"
        role="tabpanel"
        id={`${idBase}-order`}
        aria-labelledby={`${idBase}-tab-order`}
      >
        {summary === '' ? (
          <p className="station-order__note">{ORDER_EMPTY}</p>
        ) : (
          <Markdown text={summary} />
        )}
      </div>
    );
  }

  function renderTab(id: OrderTab, label: string, title?: string): ReactElement {
    const isSelected: boolean = tab === id;
    return (
      <button
        type="button"
        role="tab"
        id={`${idBase}-tab-${id}`}
        className="station-order__tab"
        aria-selected={isSelected}
        aria-controls={`${idBase}-${id}`}
        tabIndex={isSelected ? 0 : -1}
        title={title}
        onClick={(): void => {
          setTab(id);
        }}
        onKeyDown={moveToNeighbor}
      >
        {label}
      </button>
    );
  }

  return (
    <div className="station-order">
      <h3 className="station-order__heading">{ORDER_HEADING}</h3>
      {summary !== '' && <p className="station-order__summary">{summary}</p>}
      {renderMeta()}
      <details className="station-order__details" onToggle={handleToggle}>
        <summary className="station-order__summary-line">
          {ORDER_READ_LABEL}
          {detail.detail !== null && (
            <small className="station-order__count">{promptLengthText(detail.detail.prompt)}</small>
          )}
        </summary>
        <div className="station-order__tabs" role="tablist" aria-label={ORDER_TABS_LABEL}>
          {renderTab('order', ORDER_TAB_ORDER_LABEL)}
          {renderTab('prompt', ORDER_TAB_PROMPT_LABEL, ORDER_TAB_PROMPT_TITLE)}
        </div>
        {renderPanel()}
      </details>
    </div>
  );
}

/** Pfeiltasten links und rechts wählen den Nachbarreiter. */
function moveToNeighbor(event: KeyboardEvent<HTMLButtonElement>): void {
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') {
    return;
  }
  event.preventDefault();
  const tabs: HTMLButtonElement[] = Array.from(
    event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>('[role="tab"]') ?? [],
  );
  const step: number = event.key === 'ArrowRight' ? 1 : -1;
  const index: number = tabs.indexOf(event.currentTarget);
  const next: HTMLButtonElement | undefined = tabs[(index + step + tabs.length) % tabs.length];
  next?.focus();
  next?.click();
}
