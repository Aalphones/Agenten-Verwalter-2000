import type { ReactElement, ReactNode } from 'react';
import './ReportTidyState.css';

interface ReportStateBarProps {
  tone: 'running' | 'waiting';
  title: string;
  lines: readonly string[];
  isBusy?: boolean;
  /** Die Knöpfe der Leiste. */
  children?: ReactNode;
}

/** Die Zustandsleiste des Berichts: Titel, Nebenzeilen und Knöpfe; mit `isBusy` läuft ein Balken mit. */
export function ReportStateBar({
  tone,
  title,
  lines,
  isBusy = false,
  children = null,
}: ReportStateBarProps): ReactElement {
  return (
    <div className={`report-state report-state--${tone}`} role="status">
      {isBusy && <span className="report-state__spin" aria-hidden="true" />}
      <p className="report-state__text">
        <b>{title}</b>
        {lines.map((line: string) => (
          <span key={line} className="report-state__sub">
            {line}
          </span>
        ))}
      </p>
      {children !== null && <div className="report-state__actions">{children}</div>}
      {isBusy && (
        <span className="report-state__bar" aria-hidden="true">
          <i />
        </span>
      )}
    </div>
  );
}
