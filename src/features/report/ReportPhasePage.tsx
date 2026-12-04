import { useEffect, useMemo, useRef, useState } from 'react';
import type { ReactElement } from 'react';
import { ReportChecks } from '@/features/report/ReportChecks';
import { FIGURE_DRAWN_EVENT } from '@/features/report/ReportDiagram';
import { ReportFigureBlock } from '@/features/report/ReportFigure';
import { ReportResult } from '@/features/report/ReportResult';
import { ReportReviewSection } from '@/features/report/ReportReviewSection';
import { ReportRoutine } from '@/features/report/ReportRoutine';
import { ReportScreens } from '@/features/report/ReportScreens';
import { ReportStop } from '@/features/report/ReportStop';
import { ReportTidyState } from '@/features/report/ReportTidyState';
import { ReportWay } from '@/features/report/ReportWay';
import { ReportPhaseKeyContext } from '@/features/report/reportCommentsContext';
import { ReportSeverityContext } from '@/features/report/reportSeverityContext';
import {
  scopeOf,
  severityByEntry,
  splitStops,
  stopByIndex,
  type SplitStops,
} from '@/features/report/reportDigest';
import {
  CHECK_GROUP_TITLE,
  NEXT_LABEL,
  NOTHING_TO_CHECK_TEXT,
  STOPS_GROUP_TITLE,
  OUTSIDE_LABEL,
  PREVIOUS_LABEL,
  phaseHeading,
  pluralize,
  toCheckText,
} from '@/features/report/reportTexts';
import type { FindingSeverity } from '@/lib/bindings/FindingSeverity';
import type { ReportFigure } from '@/lib/bindings/ReportFigure';
import type { ReportPhase } from '@/lib/bindings/ReportPhase';
import type { ReportRepository } from '@/lib/bindings/ReportRepository';
import type { ReportStop as ReportStopData } from '@/lib/bindings/ReportStop';
import { formatCount } from '@/features/changes/changesScope';
import { useReportStore, type ReportFocus } from '@/stores/report';
import './ReportPhasePage.css';

/** Wie lange der Titel eines angesprungenen Stopps hervorgehoben bleibt, in ms. */
const FLASH_MS = 1600;

export interface ReportPageLink {
  /** Schlüssel der Phase; `null` ist der Überblick. */
  key: string | null;
  title: string;
}

interface ReportPhasePageProps {
  implementationId: string;
  phase: ReportPhase;
  previous: ReportPageLink | null;
  next: ReportPageLink | null;
  hasMargin: boolean;
  onShowPage: (key: string | null) => void;
  onOpenFile: (repositoryKey: string, path: string, line: number | null) => void;
}

/** Die Seite einer Phase: TL;DR, Prüfzeile, Schaubilder, „Zu prüfen“ als Karten, „weitere Stellen“, Befunde, dann
 *  zugeklappt Sichtabnahme und Arbeitsweg. */
export function ReportPhasePage({
  implementationId,
  phase,
  previous,
  next,
  hasMargin,
  onShowPage,
  onOpenFile,
}: ReportPhasePageProps): ReactElement {
  const [flashIndex, setFlashIndex] = useState<number | null>(null);
  /** Nummern der aufgeklappten Stopps; der Inhalt einer Karte wird erst gezeichnet, wenn sie hier steht. */
  const [openStops, setOpenStops] = useState<readonly number[]>([]);
  const [isRoutineOpen, setIsRoutineOpen] = useState<boolean>(false);
  /** Der Sprung, zu dem gescrollt wird, sobald seine Karte offen im DOM steht. */
  const [jump, setJump] = useState<{ index: number } | null>(null);
  /** Der zuletzt aufgenommene Sprung des Stores, damit er nur einmal öffnet. */
  const [handledFocus, setHandledFocus] = useState<ReportFocus | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const flashTimer = useRef<number | null>(null);
  /** Der angesprungene Stopp, solange der Sprung gilt: ein fertig gezeichnetes Schaubild darüber schiebt ihn weg. */
  const settlingTarget = useRef<HTMLElement | null>(null);
  const scope: string = scopeOf(implementationId, phase.phaseId);
  const focus: ReportFocus | null = useReportStore((state) => state.focus);
  const jumpToStop = useReportStore((state) => state.jumpToStop);
  const clearFocus = useReportStore((state) => state.clearFocus);
  const markVisited = useReportStore((state) => state.markVisited);
  const isRunning: boolean = phase.state === 'running';

  useEffect(() => {
    if (phase.state === 'done') {
      markVisited(implementationId, phase.phaseId);
    }
  }, [implementationId, phase.phaseId, phase.state, markVisited]);

  const split: SplitStops = useMemo(() => splitStops(phase), [phase]);
  const severities: ReadonlyMap<number, FindingSeverity> = useMemo(
    () => severityByEntry(phase),
    [phase],
  );

  const isFocusHere: boolean =
    focus !== null && focus.implementationId === implementationId && focus.phaseKey === phase.key;
  // Sprung auf einen Stopp dieser Seite: seine Karte (und bei Routine die Sammelkarte) aufklappen und hervorheben.
  // Das geschieht beim Zeichnen, damit der Inhalt der Karte schon im selben Durchgang im DOM steht.
  if (focus !== null && isFocusHere && focus !== handledFocus) {
    const index: number = focus.stopIndex;
    setHandledFocus(focus);
    if (stopByIndex(phase, index) !== undefined) {
      setOpenStops(openStops.includes(index) ? openStops : [...openStops, index]);
      if (split.routine.some((stop: ReportStopData) => stop.index === index)) {
        setIsRoutineOpen(true);
      }
      setFlashIndex(index);
      setJump({ index });
    }
  }

  useEffect(() => {
    if (isFocusHere) {
      clearFocus();
    }
  }, [isFocusHere, clearFocus]);

  // Zur geöffneten Karte scrollen. Ein zweites Mal nach dem nächsten Bild, weil die Randnotizen der Code-Blöcke
  // ihre Höhe erst beim Messen bekommen.
  useEffect(() => {
    if (jump === null) {
      return;
    }
    const target: HTMLElement | null =
      rootRef.current?.querySelector<HTMLElement>(`[data-stop="${String(jump.index)}"]`) ?? null;
    if (target === null) {
      return;
    }
    target.scrollIntoView({ block: 'start' });
    window.requestAnimationFrame(() => {
      target.scrollIntoView({ block: 'start' });
    });
    settlingTarget.current = target;
    if (flashTimer.current !== null) {
      window.clearTimeout(flashTimer.current);
    }
    flashTimer.current = window.setTimeout(() => {
      setFlashIndex(null);
      settlingTarget.current = null;
    }, FLASH_MS);
  }, [jump]);

  // Ein Schaubild, das beim Scrollen zum Stopp erst gezeichnet wird, verschiebt die Seite: erneut zum Stopp.
  useEffect(() => {
    const root: HTMLDivElement | null = rootRef.current;
    if (root === null) {
      return undefined;
    }
    function scrollToSettlingTarget(): void {
      settlingTarget.current?.scrollIntoView({ block: 'start' });
    }
    root.addEventListener(FIGURE_DRAWN_EVENT, scrollToSettlingTarget);
    return (): void => {
      root.removeEventListener(FIGURE_DRAWN_EVENT, scrollToSettlingTarget);
    };
  }, []);

  useEffect(
    () => (): void => {
      if (flashTimer.current !== null) {
        window.clearTimeout(flashTimer.current);
      }
    },
    [],
  );

  function jumpTo(index: number): void {
    jumpToStop({ implementationId, phaseKey: phase.key, stopIndex: index });
  }

  function hasStop(index: number): boolean {
    return stopByIndex(phase, index) !== undefined;
  }

  /** Zahlen je Repository, äußere hervorgehoben; ohne Repository die Summe der Phase. */
  function renderMeta(): ReactElement {
    const commits: readonly string[] =
      phase.repositories.length === 0
        ? phase.commits
        : phase.repositories.flatMap((repository: ReportRepository) => repository.commits);
    return (
      <p className="report-phase__meta">
        {phase.repositories.length === 0 ? (
          <>
            <span>{formatCount(phase.files)} Dateien</span>
            <span>
              +{formatCount(phase.added)} −{formatCount(phase.removed)}
            </span>
          </>
        ) : (
          phase.repositories.map((repository: ReportRepository, position: number) => (
            <span
              key={`${String(position)}-${repository.label}`}
              className={repository.outside ? 'report-phase__repo--outside' : undefined}
              title={repository.outside ? OUTSIDE_LABEL : undefined}
            >
              {repository.label} · {pluralize(repository.files, 'Datei', 'Dateien')}{' '}
              <span className="report-phase__added">+{formatCount(repository.added)}</span>{' '}
              <span className="report-phase__removed">−{formatCount(repository.removed)}</span>
            </span>
          ))
        )}
        {commits.length > 0 && <code>{commits.join(' · ')}</code>}
      </p>
    );
  }

  function setStopOpen(index: number, isOpen: boolean): void {
    setOpenStops((open: readonly number[]) => {
      if (isOpen) {
        return open.includes(index) ? open : [...open, index];
      }
      return open.filter((value: number) => value !== index);
    });
  }

  function renderStop(stop: ReportStopData, isCheck: boolean, isRow: boolean): ReactElement {
    return (
      <ReportStop
        key={stop.index}
        scope={scope}
        phase={phase}
        stop={stop}
        isFlashing={flashIndex === stop.index}
        hasMargin={hasMargin}
        isOpen={openStops.includes(stop.index)}
        isCheck={isCheck}
        isRow={isRow}
        onToggle={(isOpen: boolean): void => {
          setStopOpen(stop.index, isOpen);
        }}
        onOpenFile={onOpenFile}
      />
    );
  }

  /** Mit Gewichten „Zu prüfen“ und die Sammelkarte; ohne (ältere Ordnung) alle Stopps unter „Stopps“. */
  function renderStops(): ReactElement | null {
    if (phase.stops.length === 0) {
      return null;
    }
    if (!split.isWeighted) {
      return (
        <section className="report-phase__group">
          <h3 className="report-phase__group-head">
            {STOPS_GROUP_TITLE}
            <small>{pluralize(phase.stops.length, 'Stopp', 'Stopps')}</small>
          </h3>
          {phase.stops.map((stop: ReportStopData) => renderStop(stop, false, false))}
        </section>
      );
    }
    return (
      <section className="report-phase__group">
        <h3 className="report-phase__group-head">
          {CHECK_GROUP_TITLE}
          <small>{split.check.length > 0 ? toCheckText(split.check.length) : 'nichts'}</small>
        </h3>
        {split.check.length === 0 && <p className="report-phase__empty">{NOTHING_TO_CHECK_TEXT}</p>}
        {split.check.map((stop: ReportStopData) => renderStop(stop, true, false))}
        <ReportRoutine
          stops={split.routine}
          isOpen={isRoutineOpen}
          onToggle={setIsRoutineOpen}
          renderStop={(stop: ReportStopData): ReactElement => renderStop(stop, false, true)}
        />
      </section>
    );
  }

  function renderFooter(): ReactElement {
    return (
      <footer className="report-phase__foot">
        {previous === null ? (
          <span />
        ) : (
          <button
            type="button"
            className="report-phase__nav"
            onClick={(): void => {
              onShowPage(previous.key);
            }}
          >
            <small>{PREVIOUS_LABEL}</small>
            <span>{previous.title}</span>
          </button>
        )}
        {next === null ? (
          <span />
        ) : (
          <button
            type="button"
            className="report-phase__nav report-phase__nav--next"
            onClick={(): void => {
              onShowPage(next.key);
            }}
          >
            <small>{NEXT_LABEL}</small>
            <span>{next.title}</span>
          </button>
        )}
      </footer>
    );
  }

  return (
    <ReportPhaseKeyContext.Provider value={phase.key}>
      <ReportSeverityContext.Provider value={severities}>
        <div ref={rootRef} className="report-phase">
          <p className="report-phase__kicker">{phaseHeading(phase)}</p>
          <h2 className="report-phase__title">{phase.title}</h2>
          {renderMeta()}
          <ReportTidyState phase={phase} />
          <ReportResult phase={phase} />
          {!isRunning && phase.checks !== null && (
            <ReportChecks
              checks={phase.checks}
              phase={phase}
              onJumpToStop={jumpTo}
              onOpenFile={onOpenFile}
            />
          )}
          {phase.figures.map((figure: ReportFigure) => (
            <ReportFigureBlock
              key={`figure-${String(figure.entry)}`}
              scope={scope}
              figure={figure}
            />
          ))}
          {renderStops()}
          {phase.review !== null && (
            <ReportReviewSection
              scope={scope}
              review={phase.review}
              hasStop={hasStop}
              onJumpToStop={jumpTo}
              onOpenFile={onOpenFile}
            />
          )}
          {phase.screens.length > 0 && <ReportScreens scope={scope} screens={phase.screens} />}
          <ReportWay key={phase.phaseId} phase={phase} hasStop={hasStop} onJumpToStop={jumpTo} />
          {renderFooter()}
        </div>
      </ReportSeverityContext.Provider>
    </ReportPhaseKeyContext.Provider>
  );
}
