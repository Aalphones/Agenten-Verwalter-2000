import { useEffect, useMemo, useRef, useState } from 'react';
import type { ReactElement } from 'react';
import { Popover } from '@/components/Popover';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatClock } from '@/features/context/formatTokens';
import { MemoryOwnersBar } from '@/features/memory/MemoryOwnersBar';
import { MemoryPlacementBar } from '@/features/memory/MemoryPlacementBar';
import { MemoryProcessRow } from '@/features/memory/MemoryProcessRow';
import type { EndNotice } from '@/features/memory/MemoryProcessRow';
import { formatBytes } from '@/features/memory/formatBytes';
import { buildOwners, buildRows } from '@/features/memory/memoryModel';
import type { OwnerSegment, ProcessRow } from '@/features/memory/memoryModel';
import {
  LOAD_ERROR,
  MEMORY_TITLE,
  PROGRAMS_HINT,
  PROGRAMS_TITLE,
  SESSIONS_TITLE,
  SHOW_LESS,
  idleRuleText,
  moreLabel,
  processesLabel,
} from '@/features/memory/memoryTexts';
import { useMemoryDetails } from '@/features/memory/useMemoryDetails';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { MemoryProgram } from '@/lib/bindings/MemoryProgram';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { formatGigabytes, memorySeverityOf } from '@/lib/memory';
import type { Severity } from '@/lib/severity';
import { useMemoryStore } from '@/stores/memory';
import './MemoryPopover.css';

const MEMORY_POPOVER_WIDTH = 400;
const COLLAPSED_ROW_COUNT = 8;

interface MemoryPopoverProps {
  projects: readonly ProjectSummary[];
  sessions: readonly SessionSummary[];
}

/** Speicher-Fenster an der Speicher-Kachel: wer belegt, wo es liegt, welche Prozesse zählen. */
export function MemoryPopover({ projects, sessions }: MemoryPopoverProps): ReactElement {
  const closePopover = useMemoryStore((state) => state.closePopover);
  const { details, error, reload } = useMemoryDetails();
  const [hotKey, setHotKey] = useState<string | null>(null);
  const [isShowingAll, setIsShowingAll] = useState<boolean>(false);
  const [notices, setNotices] = useState<readonly EndNotice[]>([]);
  const listRef = useRef<HTMLUListElement>(null);

  const rows: ProcessRow[] = useMemo(
    () => (details === null ? [] : buildRows(details, sessions, projects)),
    [details, sessions, projects],
  );
  const owners: OwnerSegment[] = useMemo(
    () => (details === null ? [] : buildOwners(details, rows, projects)),
    [details, rows, projects],
  );
  const visibleNotices: EndNotice[] = notices.filter(
    (notice: EndNotice) =>
      !rows.some((row: ProcessRow) => row.key === notice.key && row.pid !== notice.pid),
  );
  const isExpanded: boolean = isShowingAll || hotKey !== null;
  const visibleRows: ProcessRow[] = isExpanded ? rows : rows.slice(0, COLLAPSED_ROW_COUNT);
  const hiddenCount: number = rows.length - visibleRows.length;

  useEffect(() => {
    if (hotKey === null) {
      return;
    }
    const first: Element | undefined = Array.from(
      listRef.current?.querySelectorAll('[data-owner]') ?? [],
    ).find((element: Element) => element.getAttribute('data-owner') === hotKey);
    first?.scrollIntoView({ block: 'nearest' });
  }, [hotKey]);

  function toggleHot(key: string): void {
    setHotKey((current: string | null) => (current === key ? null : key));
  }

  function handleEnded(notice: EndNotice): void {
    setNotices((current: readonly EndNotice[]) => [...current, notice]);
    reload();
  }

  return (
    <Popover
      label={MEMORY_TITLE}
      placement="above"
      align="start"
      width={MEMORY_POPOVER_WIDTH}
      onClose={closePopover}
    >
      <div className="memory-popover">
        {details === null ? (
          <>
            <h2 className="memory-popover__title">{MEMORY_TITLE}</h2>
            <p className={error === null ? 'memory-popover__note' : 'memory-popover__error'}>
              {error === null ? 'Lädt …' : `${LOAD_ERROR}: ${error}`}
            </p>
          </>
        ) : (
          <>
            <Head details={details} />
            {error !== null && <p className="memory-popover__error">{`${LOAD_ERROR}: ${error}`}</p>}
            <MemoryOwnersBar
              segments={owners}
              limitBytes={details.snapshot.limitBytes}
              commitBytes={details.snapshot.commitBytes}
              countsReserved={details.snapshot.countsReserved}
              hotKey={hotKey}
              onToggle={toggleHot}
            />
            <MemoryPlacementBar snapshot={details.snapshot} />
            <section aria-label={SESSIONS_TITLE}>
              <h3 className="memory-popover__subtitle">
                {SESSIONS_TITLE}
                <span>{`${String(rows.length)} · ${formatBytes(rows.reduce((sum: number, row: ProcessRow) => sum + row.bytes, 0))}`}</span>
              </h3>
              <ul ref={listRef} className="memory-popover__rows">
                {visibleNotices.map((notice: EndNotice) => (
                  <li
                    key={`notice:${notice.key}:${String(notice.pid)}`}
                    className="memory-popover__notice"
                  >
                    {notice.text}
                  </li>
                ))}
                {visibleRows.map((row: ProcessRow) => (
                  <MemoryProcessRow
                    key={row.key}
                    row={row}
                    isHot={hotKey === row.ownerKey}
                    isDimmed={hotKey !== null && hotKey !== row.ownerKey}
                    onEnded={handleEnded}
                  />
                ))}
              </ul>
              {rows.length > COLLAPSED_ROW_COUNT && hotKey === null && (
                <button
                  type="button"
                  className="memory-popover__more"
                  onClick={(): void => {
                    setIsShowingAll((current: boolean) => !current);
                  }}
                >
                  {isShowingAll ? SHOW_LESS : moreLabel(hiddenCount)}
                </button>
              )}
            </section>
            {details.programs.length > 0 && (
              <section aria-label={PROGRAMS_TITLE}>
                <h3 className="memory-popover__subtitle">
                  {PROGRAMS_TITLE}
                  <span>{PROGRAMS_HINT}</span>
                </h3>
                <ul className="memory-popover__programs">
                  {details.programs.map((program: MemoryProgram) => (
                    <li key={program.name}>
                      <span>
                        {program.name}
                        <span className="memory-popover__program-meta">
                          {processesLabel(program.processes)}
                        </span>
                      </span>
                      <span className="memory-popover__bytes">{formatBytes(program.bytes)}</span>
                    </li>
                  ))}
                </ul>
              </section>
            )}
            <div className="memory-popover__foot">
              <span>
                {idleRuleText(details.snapshot.level !== 'ok', details.snapshot.idleMinutes)}
              </span>
              <span>{`Stand ${formatClock(details.snapshot.measuredAt)}`}</span>
            </div>
          </>
        )}
      </div>
    </Popover>
  );
}

interface HeadProps {
  details: MemoryDetails;
}

function Head({ details }: HeadProps): ReactElement {
  const snapshot = details.snapshot;
  const severity: Severity = memorySeverityOf(snapshot.percent);
  return (
    <div className={`memory-popover__head severity severity--${severity}`}>
      <h2 className="memory-popover__title">{MEMORY_TITLE}</h2>
      <span className="memory-popover__sum">
        <SeverityIcon severity={severity} size={13} />
        {`${formatGigabytes(snapshot.commitBytes)} von ${formatGigabytes(snapshot.limitBytes)} · ${String(snapshot.percent)} %`}
      </span>
    </div>
  );
}
