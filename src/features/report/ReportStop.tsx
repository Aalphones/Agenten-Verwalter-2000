import type { ReactElement, SyntheticEvent } from 'react';
import { ReportCodeBlock } from '@/features/report/ReportCode';
import { ReportCommentButton } from '@/features/report/ReportCommentButton';
import { ReportCommentCards } from '@/features/report/ReportCommentCards';
import { ReportFigureBlock } from '@/features/report/ReportFigure';
import { ReportRetidyButton } from '@/features/report/ReportRetidyButton';
import { ReportIcon, type ReportIconName } from '@/features/report/ReportIcon';
import {
  useReportCommenting,
  type EntryTarget,
  type ReportCommenting,
} from '@/features/report/reportCommentsContext';
import {
  DERIVED_STOP_LABEL,
  EXPLAIN_LABEL,
  OUTSIDE_LABEL,
  UNEXPLAINED_TEXT,
  pluralize,
  stopKindLabel,
} from '@/features/report/reportTexts';
import type { ReportBlock } from '@/lib/bindings/ReportBlock';
import type { ReportCode } from '@/lib/bindings/ReportCode';
import type { ReportPhase } from '@/lib/bindings/ReportPhase';
import type { ReportStop as ReportStopData } from '@/lib/bindings/ReportStop';
import './ReportStop.css';

const KIND_ICONS: readonly ReportIconName[] = ['data', 'sec', 'flow', 'ui'];
const SECURITY_KIND = 'sec';
/** So viele Dateinamen stehen rechts in der zugeklappten Karte. */
const SUMMARY_FILES = 2;

interface ReportStopProps {
  /** Bereich der Phase (`scopeOf`). */
  scope: string;
  phase: ReportPhase;
  stop: ReportStopData;
  isFlashing: boolean;
  hasMargin: boolean;
  /** Die Karte ist offen; erst dann wird ihr Inhalt gezeichnet, damit die Randnotizen messen können. */
  isOpen: boolean;
  /** „Zu prüfen“: Seitenlinie Bernstein statt grau. */
  isCheck: boolean;
  /** Zeile in der Sammelkarte „weitere Stellen“ statt eigener Karte. */
  isRow?: boolean;
  onToggle: (isOpen: boolean) => void;
  onOpenFile: (repositoryKey: string, path: string, line: number | null) => void;
}

function kindIcon(kind: string): ReportIconName | null {
  return KIND_ICONS.find((name: ReportIconName) => name === kind) ?? null;
}

function codeBlocks(stop: ReportStopData): ReportCode[] {
  return stop.blocks.filter(
    (block: ReportBlock): block is Extract<ReportBlock, { type: 'code' }> => block.type === 'code',
  );
}

function fileNames(stop: ReportStopData): string[] {
  const names: string[] = [];
  for (const code of codeBlocks(stop)) {
    const name: string = code.path.slice(code.path.lastIndexOf('/') + 1);
    if (!names.includes(name)) {
      names.push(name);
    }
  }
  return names;
}

/** Ein Stopp als Karte der Phasen-Seite: zugeklappt Art, Titel, Worauf achten und Dateien, offen Urheber, Lead und Blöcke. */
export function ReportStop({
  scope,
  phase,
  stop,
  isFlashing,
  hasMargin,
  isOpen,
  isCheck,
  isRow = false,
  onToggle,
  onOpenFile,
}: ReportStopProps): ReactElement {
  const icon: ReportIconName | null = kindIcon(stop.kind);
  const commenting: ReportCommenting = useReportCommenting();
  const target: EntryTarget = {
    entry: stop.lead?.entry ?? null,
    label: stop.title,
    slot: `s${String(stop.index)}`,
  };
  // Haikus Erklärung steht nur am ersten Block; sie gilt dem ganzen Stopp.
  const isUnexplained: boolean =
    stop.derived && codeBlocks(stop).every((code: ReportCode) => code.notes.length === 0);

  function renderUnexplained(): ReactElement {
    return (
      <>
        <span>{UNEXPLAINED_TEXT}</span>
        {phase.tidyingSince === null && (
          <ReportRetidyButton phase={phase} label={EXPLAIN_LABEL} variant="link" />
        )}
      </>
    );
  }

  /** Art und Urheber; ein Stopp aus dem Diff nennt stattdessen Umfang und Herkunft. */
  function renderOrigin(): ReactElement {
    if (!stop.derived) {
      return (
        <>
          <span
            className={`report-stop__kind${stop.kind === SECURITY_KIND ? ' report-stop__kind--security' : ''}`}
          >
            {icon !== null && <ReportIcon name={icon} />}
            {stopKindLabel(stop.kind)}
          </span>
          <span>{stop.by}</span>
          {stop.outside && (
            <span className="report-stop__tag report-stop__tag--outside">{OUTSIDE_LABEL}</span>
          )}
        </>
      );
    }
    const blocks: ReportCode[] = codeBlocks(stop);
    const added: number = blocks.reduce((sum: number, code: ReportCode) => sum + code.added, 0);
    const removed: number = blocks.reduce((sum: number, code: ReportCode) => sum + code.removed, 0);
    return (
      <>
        <span>
          {pluralize(blocks.length, 'Datei', 'Dateien')} ·{' '}
          <span className="report-stop__added">+{added}</span>{' '}
          <span className="report-stop__removed">−{removed}</span>
        </span>
        {stop.outside && (
          <span className="report-stop__tag report-stop__tag--outside">{OUTSIDE_LABEL}</span>
        )}
        <span className="report-stop__tag">{DERIVED_STOP_LABEL}</span>
      </>
    );
  }

  const files: string[] = fileNames(stop);
  const shownFiles: string = files.slice(0, SUMMARY_FILES).join(' · ');
  const moreFiles: string =
    files.length > SUMMARY_FILES ? ` +${String(files.length - SUMMARY_FILES)}` : '';
  const weightClass: string = isCheck ? 'report-stop--check' : 'report-stop--routine';
  const classes: string[] = ['report-stop', isRow ? 'report-stop--row' : weightClass];
  if (isFlashing) {
    classes.push('report-stop--flash');
  }

  return (
    <>
      <details
        className={classes.join(' ')}
        data-stop={stop.index}
        open={isOpen}
        onToggle={(event: SyntheticEvent<HTMLDetailsElement>): void => {
          onToggle(event.currentTarget.open);
        }}
      >
        <summary className="report-stop__summary">
          <span className="report-stop__icon" title={stopKindLabel(stop.kind)}>
            <ReportIcon name={icon ?? 'flow'} />
          </span>
          <span className="report-stop__title">{stop.title}</span>
          {!isRow && stop.look !== null && <span className="report-stop__look">{stop.look}</span>}
          <span className="report-stop__files">
            {shownFiles}
            {moreFiles}
          </span>
        </summary>
        {isOpen && (
          <div className="report-stop__body">
            <p className="report-stop__meta">
              {renderOrigin()}
              {commenting.isEnabled && (
                <span className="report-stop__comment">
                  <ReportCommentButton
                    ariaLabel={`Kommentar zum Stopp ${stop.title}`}
                    onComment={(anchor: Element): void => {
                      commenting.commentOnEntry(anchor, target);
                    }}
                  />
                </span>
              )}
            </p>
            {isRow && stop.look !== null && (
              <p className="report-stop__look-line">
                <ReportIcon name="eye" />
                <span>{stop.look}</span>
              </p>
            )}
            {stop.lead !== null && <p className="report-stop__lead">{stop.lead.text}</p>}
            {stop.blocks.map((block: ReportBlock, position: number) => {
              if (block.type === 'code') {
                return (
                  <ReportCodeBlock
                    key={`${block.repositoryKey}:${block.path}:${String(position)}`}
                    code={block}
                    hasMargin={hasMargin}
                    tidiedAt={phase.tidiedAt}
                    unexplained={isUnexplained ? renderUnexplained() : null}
                    onOpenFile={onOpenFile}
                  />
                );
              }
              return (
                <ReportFigureBlock
                  key={`figure-${String(block.entry)}`}
                  scope={scope}
                  figure={block}
                />
              );
            })}
          </div>
        )}
      </details>
      <ReportCommentCards comments={commenting.commentsOfEntry(target)} />
    </>
  );
}
