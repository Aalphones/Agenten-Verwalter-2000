import type { ReactElement } from 'react';
import { useNow } from '@/features/background/useNow';
import { ReportStateBar } from '@/features/report/ReportStateBar';
import type { SummaryState } from '@/features/report/reportDigest';
import {
  CANCEL_FAILED_PREFIX,
  CANCEL_LABEL,
  SUMMARY_FAILED_PREFIX,
  SUMMARY_FAILED_TITLE,
  SUMMARY_MISSING_HINT,
  SUMMARY_MISSING_TITLE,
  SUMMARY_PENDING_TITLE,
  SUMMARY_REWRITE_LABEL,
  SUMMARY_WRITE_LABEL,
  SUMMARY_WRITE_NOW_LABEL,
  SUMMARY_WRITING_HINT,
  SUMMARY_WRITING_TITLE,
} from '@/features/report/reportTexts';
import type { ReportView } from '@/lib/bindings/ReportView';
import { cancelSummary, summarizeReport } from '@/lib/report';
import { useActionError } from '@/lib/useActionError';
import './ReportButton.css';

const MS_PER_SECOND = 1000;

interface ReportSummaryStateProps {
  report: ReportView;
  state: SummaryState;
}

/** Die Zustandsleiste des Überblicks, solange kein Fazit steht (oder das letzte nicht entstand). Ein Fazit, das
 *  steht und nicht gerade neu geschrieben wird, hat keine Leiste. */
export function ReportSummaryState({
  report,
  state,
}: ReportSummaryStateProps): ReactElement | null {
  const now: number = useNow(state === 'writing');
  const { error, run } = useActionError(report.implementationId);
  const errorLines: string[] = error === null ? [] : [error];

  function write(): void {
    run(() => summarizeReport(report.implementationId), SUMMARY_FAILED_PREFIX);
  }

  if (state === 'writing') {
    const seconds: number = Math.max(
      0,
      Math.floor((now - (report.summarizingSince ?? now)) / MS_PER_SECOND),
    );
    return (
      <ReportStateBar
        tone="running"
        isBusy
        title={SUMMARY_WRITING_TITLE}
        lines={[`seit ${String(seconds)} s · ${SUMMARY_WRITING_HINT}`, ...errorLines]}
      >
        <button
          type="button"
          className="report-button"
          onClick={(): void => {
            run(() => cancelSummary(report.implementationId), CANCEL_FAILED_PREFIX);
          }}
        >
          {CANCEL_LABEL}
        </button>
      </ReportStateBar>
    );
  }

  if (state === 'pending') {
    return (
      <ReportStateBar tone="running" title={SUMMARY_PENDING_TITLE} lines={errorLines}>
        <button type="button" className="report-button" onClick={write}>
          {SUMMARY_WRITE_NOW_LABEL}
        </button>
      </ReportStateBar>
    );
  }

  if (state === 'missing') {
    return (
      <ReportStateBar
        tone="waiting"
        title={SUMMARY_MISSING_TITLE}
        lines={[SUMMARY_MISSING_HINT, ...errorLines]}
      >
        <button type="button" className="report-button report-button--primary" onClick={write}>
          {SUMMARY_WRITE_LABEL}
        </button>
      </ReportStateBar>
    );
  }

  if (report.summaryError !== null) {
    return (
      <ReportStateBar
        tone="waiting"
        title={SUMMARY_FAILED_TITLE}
        lines={[report.summaryError, ...errorLines]}
      >
        <button type="button" className="report-button" onClick={write}>
          {SUMMARY_REWRITE_LABEL}
        </button>
      </ReportStateBar>
    );
  }

  return null;
}
