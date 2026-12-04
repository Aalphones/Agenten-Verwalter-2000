import type { ReactElement } from 'react';
import { ReportIcon, type ReportIconName } from '@/features/report/ReportIcon';
import type { SummaryItem } from '@/lib/bindings/SummaryItem';
import type { TodoKind } from '@/lib/bindings/TodoKind';
import './ReportSummaryList.css';

/** Ein Punkt einer Liste des Überblicks; `kind` wählt Symbol und Farbe, ohne ihn gilt die Art der Liste. */
export interface SummaryListItem extends SummaryItem {
  kind?: TodoKind;
}

export type SummaryListTone = 'change' | 'decide' | 'todo';

/** Springt auf die Phase; mit `stop` klappt die Seite diesen Stopp auf. */
export type SummaryGo = (phaseKey: string, stop: number | null) => void;

interface ReportSummaryListProps {
  items: readonly SummaryListItem[];
  tone: SummaryListTone;
  onGo: SummaryGo;
}

function iconOf(tone: SummaryListTone, item: SummaryListItem): ReportIconName {
  if (tone === 'todo') {
    return item.kind ?? 'note';
  }
  return tone;
}

function modifierOf(tone: SummaryListTone, item: SummaryListItem): string {
  return tone === 'todo' ? (item.kind ?? 'note') : tone;
}

/** Eine Liste mit Sprungzielen: je Punkt ein Knopf mit Symbol, Text, Halbsatz und „Phase n ›“. */
export function ReportSummaryList({ items, tone, onGo }: ReportSummaryListProps): ReactElement {
  return (
    <ul className="report-summary-list">
      {items.map((item: SummaryListItem, position: number) => (
        <li key={`${item.phaseKey}-${String(item.stop)}-${String(position)}`}>
          <button
            type="button"
            className={`report-summary-list__link report-summary-list__link--${modifierOf(tone, item)}`}
            onClick={(): void => {
              onGo(item.phaseKey, item.stop);
            }}
          >
            <ReportIcon name={iconOf(tone, item)} />
            <span>{item.text}</span>
            {item.sub !== null && <small>{item.sub}</small>}
            <span className="report-summary-list__go">Phase {item.phaseKey} ›</span>
          </button>
        </li>
      ))}
    </ul>
  );
}

interface ReportSummaryStepsProps {
  items: readonly SummaryItem[];
  onGo: SummaryGo;
}

/** „In der App ansehen“: nummerierte Schritte ohne Häkchen, je Schritt ein Sprung auf die Phase. */
export function ReportSummarySteps({ items, onGo }: ReportSummaryStepsProps): ReactElement {
  return (
    <ol className="report-summary-steps">
      {items.map((item: SummaryItem, position: number) => (
        <li key={`${item.phaseKey}-${String(item.stop)}-${String(position)}`}>
          {item.text}
          <button
            type="button"
            className="report-summary-steps__go"
            onClick={(): void => {
              onGo(item.phaseKey, item.stop);
            }}
          >
            Phase {item.phaseKey} ›
          </button>
        </li>
      ))}
    </ol>
  );
}
