import type { ReactElement } from 'react';
import { ReportIcon } from '@/features/report/ReportIcon';
import { ReportSummaryPicture } from '@/features/report/ReportSummaryPicture';
import {
  ReportSummaryList,
  ReportSummarySteps,
  type SummaryGo,
  type SummaryListItem,
} from '@/features/report/ReportSummaryList';
import { ReportSummaryState } from '@/features/report/ReportSummaryState';
import {
  checksSummary,
  openFindings,
  overviewFacts,
  riskItems,
  stopCounts,
  summaryState,
  type ChecksSummary,
  type OpenFinding,
  type OverviewFacts,
  type RiskItem,
  type StopCounts,
  type SummaryState,
} from '@/features/report/reportDigest';
import {
  CHANGES_TITLE,
  CHECK_TITLE,
  DECISIONS_TITLE,
  NOT_YET_TEXT,
  OVERVIEW_TITLE,
  PHASES_TITLE,
  PICTURE_TITLE,
  REPORT_TITLE,
  RISKS_AND_FINDINGS_TITLE,
  SCREENS_LINK_LABEL,
  SUMMARY_ORIGIN,
  TLDR_LABEL,
  TODO_TITLE,
  formatStamp,
  phaseStamp,
  pluralize,
  toCheckText,
} from '@/features/report/reportTexts';
import { formatCount } from '@/features/changes/changesScope';
import type { ReportPhase } from '@/lib/bindings/ReportPhase';
import type { ReportSummary } from '@/lib/bindings/ReportSummary';
import type { ReportView } from '@/lib/bindings/ReportView';
import type { SummaryTodo } from '@/lib/bindings/SummaryTodo';
import './ReportOverview.css';

interface ReportOverviewProps {
  report: ReportView;
  implementationTitle: string;
  onShowPage: (key: string | null) => void;
  onJumpToStop: (phaseKey: string, stopIndex: number) => void;
}

/** „Prüfkette grün in 3 von 4 Phasen“; nach Tests und Lücken fragt die Phasenseite. */
function checksLine(summary: ChecksSummary): string {
  return `Prüfkette grün in ${String(summary.chainGreen)} von ${String(summary.phases)} Phasen`;
}

interface FactsLineProps {
  facts: OverviewFacts;
  checks: ChecksSummary;
}

/** Die Kennzahlen als eine Zeile unter dem Titel. */
function FactsLine({ facts, checks }: FactsLineProps): ReactElement {
  return (
    <p className="report-overview__facts">
      <span>
        <b>{facts.phasesBegun}</b> von {facts.phasesTotal} Phasen
        {facts.hasRunning && ', eine läuft'}
      </span>
      <span>
        <b>{formatCount(facts.commits)}</b> Commits
      </span>
      <span>
        <b>{formatCount(facts.files)}</b> Dateien{' '}
        <span className="report-overview__add">+{formatCount(facts.added)}</span>{' '}
        <span className="report-overview__del">−{formatCount(facts.removed)}</span>
      </span>
      {checks.phases > 0 && (
        <span>
          <ReportIcon name="check" />
          {checksLine(checks)}
        </span>
      )}
    </p>
  );
}

/** Ohne Fazit verschwindet kein Risiko: alle Risiken und Befunde der Stationen, mechanisch gesammelt. */
function collectedItems(
  risks: readonly RiskItem[],
  findings: readonly OpenFinding[],
): SummaryListItem[] {
  const fromRisks: SummaryListItem[] = risks.map((item: RiskItem) => ({
    text: item.headline,
    sub: item.path,
    phaseKey: item.phaseKey,
    stop: item.stop.index,
    kind: 'risk',
  }));
  const fromFindings: SummaryListItem[] = findings.map((item: OpenFinding) => ({
    text: item.headline,
    sub: `Review ${item.by}`,
    phaseKey: item.phase.key,
    stop: item.finding.stop,
    kind:
      item.finding.severity === 'must'
        ? 'must'
        : item.finding.severity === 'minor'
          ? 'note'
          : 'risk',
  }));
  return [...fromRisks, ...fromFindings];
}

function todoItems(todo: readonly SummaryTodo[]): SummaryListItem[] {
  return todo.map((item: SummaryTodo) => ({ ...item }));
}

/** Überblick: Kennzahlen, Fazit der Umsetzung (oder dessen Zustand mit allen Risiken) und die Phasen mit ihrem
 *  Ergebnis. */
export function ReportOverview({
  report,
  implementationTitle,
  onShowPage,
  onJumpToStop,
}: ReportOverviewProps): ReactElement {
  const state: SummaryState = summaryState(report);
  const summary: ReportSummary | null = state === 'done' ? report.summary : null;
  const facts: OverviewFacts = overviewFacts(report);
  const checks: ChecksSummary = checksSummary(report);

  const go: SummaryGo = (phaseKey: string, stop: number | null): void => {
    if (stop === null) {
      onShowPage(phaseKey);
    } else {
      onJumpToStop(phaseKey, stop);
    }
  };

  function renderPhase(phase: ReportPhase): ReactElement {
    if (phase.state === 'notStarted') {
      return (
        <li key={phase.phaseId}>
          <div className="report-overview__phase report-overview__phase--later">
            <span className="report-overview__key">{phase.key}</span>
            <span className="report-overview__name">{phase.title}</span>
            <span className="report-overview__by">{NOT_YET_TEXT}</span>
          </div>
        </li>
      );
    }
    const isRunning: boolean = phase.state === 'running';
    const text: string = isRunning
      ? `${pluralize(phase.stops.length, 'Stopp', 'Stopps')} bisher · Ergebnis folgt`
      : (phase.result ?? '');
    const counts: StopCounts = stopCounts(phase);
    return (
      <li key={phase.phaseId}>
        <button
          type="button"
          className="report-overview__phase"
          onClick={(): void => {
            onShowPage(phase.key);
          }}
        >
          <span className="report-overview__key">{phase.key}</span>
          <span className="report-overview__name">{phase.title}</span>
          <span className="report-overview__text">{text}</span>
          <span className="report-overview__phase-facts">
            {counts.isWeighted ? (
              <>
                <span className="report-overview__to-check">{toCheckText(counts.check)}</span>
                <span>{counts.routine} Routine</span>
              </>
            ) : (
              <span>{pluralize(phase.stops.length, 'Stopp', 'Stopps')}</span>
            )}
            {phase.figures.length > 0 && (
              <span>{pluralize(phase.figures.length, 'Schaubild', 'Schaubilder')}</span>
            )}
            {phase.screens.length > 0 && (
              <span>
                {SCREENS_LINK_LABEL}: {pluralize(phase.screens.length, 'Bildschirm', 'Bildschirme')}
                {phase.screens.some((screen) => screen.deviation !== null) &&
                  `, ${String(phase.screens.filter((screen) => screen.deviation !== null).length)} mit Abweichung`}
              </span>
            )}
          </span>
          <span className="report-overview__by">
            {phase.stationLabel} · {phaseStamp(phase)}
            {phase.commits.length > 0 && <code>{phase.commits.join(' · ')}</code>}
          </span>
        </button>
      </li>
    );
  }

  const phases: ReactElement = (
    <>
      <h3 className="report-overview__heading">{PHASES_TITLE}</h3>
      <ol className="report-overview__phases">{report.phases.map(renderPhase)}</ol>
    </>
  );

  const head: ReactElement = (
    <>
      <p className="report-overview__kicker">
        {REPORT_TITLE} · Umsetzung {implementationTitle}
      </p>
      <h2 className="report-overview__title">{OVERVIEW_TITLE}</h2>
      <FactsLine facts={facts} checks={checks} />
    </>
  );

  if (summary === null) {
    const collected: SummaryListItem[] = collectedItems(riskItems(report), openFindings(report));
    return (
      <div className="report-overview">
        {head}
        <div className="report-overview__state">
          <ReportSummaryState report={report} state={state} />
        </div>
        <h3 className="report-overview__heading">
          {RISKS_AND_FINDINGS_TITLE}
          <small>{collected.length} von den Stationen</small>
        </h3>
        <ReportSummaryList items={collected} tone="todo" onGo={go} />
        {phases}
      </div>
    );
  }

  return (
    <div className="report-overview">
      {head}
      <ReportSummaryState report={report} state={state} />
      <p className="report-overview__tldr">
        <span className="report-overview__tldr-label">{TLDR_LABEL}</span>
        {summary.tldr}
      </p>
      <p className="report-overview__origin">
        <ReportIcon name="spark" />
        <b>{SUMMARY_ORIGIN}</b> {formatStamp(summary.at)}
      </p>
      <h3 className="report-overview__heading">
        {CHANGES_TITLE}
        <small>{pluralize(summary.changes.length, 'Änderung', 'Änderungen')}</small>
      </h3>
      <ReportSummaryList items={summary.changes} tone="change" onGo={go} />
      {summary.picture !== null && (
        <>
          <h3 className="report-overview__heading">{PICTURE_TITLE}</h3>
          <ReportSummaryPicture picture={summary.picture} />
        </>
      )}
      <div className="report-overview__grid">
        <section>
          <h3 className="report-overview__heading">
            {TODO_TITLE}
            <small>{pluralize(summary.todo.length, 'Punkt', 'Punkte')}</small>
          </h3>
          <ReportSummaryList items={todoItems(summary.todo)} tone="todo" onGo={go} />
          <h3 className="report-overview__heading report-overview__heading--sub">
            {CHECK_TITLE}
            <small>{pluralize(summary.check.length, 'Schritt', 'Schritte')}</small>
          </h3>
          <ReportSummarySteps items={summary.check} onGo={go} />
        </section>
        <section>
          <h3 className="report-overview__heading">
            {DECISIONS_TITLE}
            <small>{pluralize(summary.decisions.length, 'Punkt', 'Punkte')}</small>
          </h3>
          <ReportSummaryList items={summary.decisions} tone="decide" onGo={go} />
        </section>
      </div>
      {phases}
    </div>
  );
}
