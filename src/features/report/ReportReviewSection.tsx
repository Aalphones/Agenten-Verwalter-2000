import type { ReactElement } from 'react';
import { ReportFigureBlock } from '@/features/report/ReportFigure';
import { ReportIcon } from '@/features/report/ReportIcon';
import { ReportSeverity } from '@/features/report/ReportSeverity';
import { splitNote } from '@/features/report/reportDigest';
import { FINDINGS_GROUP_TITLE, REVIEW_TITLE } from '@/features/report/reportTexts';
import type { ReportFigure } from '@/lib/bindings/ReportFigure';
import type { FindingSeverity } from '@/lib/bindings/FindingSeverity';
import type { ReportFinding } from '@/lib/bindings/ReportFinding';
import type { ReportReview } from '@/lib/bindings/ReportReview';
import './ReportReviewSection.css';

const NO_FINDINGS_TEXT = 'keine Befunde';
const SEVERITY_ORDER: readonly (FindingSeverity | null)[] = ['must', 'should', 'minor', null];

/** Die schwersten zuerst; gleich schwere bleiben in ihrer Reihenfolge. */
function bySeverity(findings: readonly ReportFinding[]): ReportFinding[] {
  return [...findings].sort(
    (first: ReportFinding, second: ReportFinding) =>
      SEVERITY_ORDER.indexOf(first.severity) - SEVERITY_ORDER.indexOf(second.severity),
  );
}

interface ReportReviewSectionProps {
  /** Bereich der Phase (`scopeOf`). */
  scope: string;
  review: ReportReview;
  hasStop: (index: number) => boolean;
  onJumpToStop: (index: number) => void;
  onOpenFile: (repositoryKey: string, path: string, line: number | null) => void;
}

/** Befunde der Review-Station einer Phase: offene zuerst, behobene eingeklappt, dazu der Platz für ihr Schaubild. */
export function ReportReviewSection({
  scope,
  review,
  hasStop,
  onJumpToStop,
  onOpenFile,
}: ReportReviewSectionProps): ReactElement {
  const total: number = review.open.length + review.resolved.length;
  const summary: string =
    total === 0
      ? NO_FINDINGS_TEXT
      : `${String(review.open.length)} offen · ${String(review.resolved.length)} behoben`;

  function renderFinding(finding: ReportFinding, isResolved: boolean): ReactElement {
    const location = finding.location;
    const stop: number | null = finding.stop;
    function renderTarget(): ReactElement | null {
      if (stop !== null && hasStop(stop)) {
        return (
          <button
            type="button"
            className="report-review__link"
            onClick={(): void => {
              onJumpToStop(stop);
            }}
          >
            <code>zum Stopp ↓</code>
          </button>
        );
      }
      if (location === null) {
        return null;
      }
      const name: string = location.path.slice(location.path.lastIndexOf('/') + 1);
      return (
        <button
          type="button"
          className="report-review__link"
          onClick={(): void => {
            onOpenFile(location.repositoryKey, location.path, location.line);
          }}
        >
          <code>{`${name}:${String(location.line)}`}</code>
        </button>
      );
    }
    const { head, rest } = splitNote(finding.headline, finding.text);
    return (
      <li
        key={finding.entry}
        className={`report-review__finding${isResolved ? ' report-review__finding--resolved' : ''}`}
      >
        <ReportIcon name={isResolved ? 'check' : 'flag'} />
        <span className="report-review__text">
          <span className="report-review__head">
            <b>{head}</b>
            {finding.severity !== null && <ReportSeverity severity={finding.severity} />}
          </span>
          {rest !== '' && <span className="report-review__more">{rest}</span>}
        </span>
        {renderTarget()}
      </li>
    );
  }

  return (
    <section className="report-review">
      <h3 className="report-review__title">
        {FINDINGS_GROUP_TITLE}
        <span className="report-review__summary">
          {REVIEW_TITLE} {review.by} · {summary}
        </span>
      </h3>
      {review.open.length > 0 && (
        <ul className="report-review__list">
          {bySeverity(review.open).map((finding: ReportFinding) => renderFinding(finding, false))}
        </ul>
      )}
      {review.figures.map((figure: ReportFigure) => (
        <ReportFigureBlock key={`figure-${String(figure.entry)}`} scope={scope} figure={figure} />
      ))}
      {review.resolved.length > 0 && (
        <details className="report-review__done">
          <summary>{review.resolved.length} behoben</summary>
          <ul className="report-review__list">
            {bySeverity(review.resolved).map((finding: ReportFinding) =>
              renderFinding(finding, true),
            )}
          </ul>
        </details>
      )}
    </section>
  );
}
