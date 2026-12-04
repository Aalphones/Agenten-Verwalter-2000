import type { ReactElement, ReactNode, SyntheticEvent } from 'react';
import { ReportIcon } from '@/features/report/ReportIcon';
import { moreSpotsTitle } from '@/features/report/reportTexts';
import type { ReportStop as ReportStopData } from '@/lib/bindings/ReportStop';
import './ReportRoutine.css';

interface ReportRoutineProps {
  stops: readonly ReportStopData[];
  isOpen: boolean;
  onToggle: (isOpen: boolean) => void;
  /** Eine Zeile je Stopp; sie klappt selbst auf. */
  renderStop: (stop: ReportStopData) => ReactNode;
}

/** Sammelkarte „weitere Stellen“: zugeklappt die Titel der Routine-Stopps, offen je Stopp eine Zeile. */
export function ReportRoutine({
  stops,
  isOpen,
  onToggle,
  renderStop,
}: ReportRoutineProps): ReactElement | null {
  if (stops.length === 0) {
    return null;
  }
  return (
    <details
      className="report-routine"
      data-routine
      open={isOpen}
      onToggle={(event: SyntheticEvent<HTMLDetailsElement>): void => {
        onToggle(event.currentTarget.open);
      }}
    >
      <summary className="report-routine__summary">
        <span className="report-routine__icon">
          <ReportIcon name="check" />
        </span>
        <span className="report-routine__title">{moreSpotsTitle(stops.length)}</span>
        <span className="report-routine__titles">
          {stops.map((stop: ReportStopData) => stop.title).join(' · ')}
        </span>
      </summary>
      {isOpen && (
        <ul className="report-routine__list">
          {stops.map((stop: ReportStopData) => (
            <li key={stop.index}>{renderStop(stop)}</li>
          ))}
        </ul>
      )}
    </details>
  );
}
