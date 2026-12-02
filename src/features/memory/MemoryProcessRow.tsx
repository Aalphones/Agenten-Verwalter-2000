import { useState } from 'react';
import type { CSSProperties, ReactElement } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { StatusIcon } from '@/components/StatusIcon';
import { formatBytes } from '@/features/memory/formatBytes';
import type { ProcessRow } from '@/features/memory/memoryModel';
import {
  CONFIRM_ACTION,
  CONFIRM_BACKGROUND,
  CONFIRM_CANCEL,
  CONFIRM_RUNNING,
  KILL_ORPHAN_TITLE,
  RETIRE_TITLE,
  endButtonLabel,
  orphanKilledText,
  orphanName,
  retiredText,
} from '@/features/memory/memoryTexts';
import { commandErrorText } from '@/lib/errors';
import { killOrphan } from '@/lib/memory';
import { retireAgent } from '@/lib/sessions';

/** Ergebniszeile, die an die Stelle einer beendeten Zeile tritt. */
export interface EndNotice {
  key: string;
  pid: number;
  text: string;
}

interface MemoryProcessRowProps {
  row: ProcessRow;
  isHot: boolean;
  isDimmed: boolean;
  onEnded: (notice: EndNotice) => void;
}

/** Eine Zeile der Session-Liste mit „Beenden“. Läuft eine Antwort oder Hintergrund-Aufgabe, fragt
 *  die Zeile vorher nach; sonst endet der Agent sofort. */
export function MemoryProcessRow({
  row,
  isHot,
  isDimmed,
  onEnded,
}: MemoryProcessRowProps): ReactElement {
  const [isConfirming, setIsConfirming] = useState<boolean>(false);
  const [isBusy, setIsBusy] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);
  const name: string = row.isOrphan ? orphanName(row.name) : row.name;

  function end(): void {
    setIsBusy(true);
    setError(null);
    const freed: string = formatBytes(row.bytes);
    const action: Promise<void> =
      row.isOrphan || row.sessionId === null
        ? killOrphan(row.pid, row.startedAt ?? 0)
        : retireAgent(row.sessionId);
    action
      .then(() => {
        setIsConfirming(false);
        onEnded({
          key: row.key,
          pid: row.pid,
          text: row.isOrphan ? orphanKilledText(freed) : retiredText(row.name, freed),
        });
      })
      .catch((reason: unknown) => {
        setError(commandErrorText(reason));
      })
      .finally(() => {
        setIsBusy(false);
      });
  }

  function requestEnd(): void {
    if (row.isBusy || row.isBackground) {
      setIsConfirming(true);
    } else {
      end();
    }
  }

  const confirmText: string = [
    row.isBusy ? CONFIRM_RUNNING : null,
    row.isBackground ? CONFIRM_BACKGROUND : null,
  ]
    .filter((part: string | null): part is string => part !== null)
    .join(' ');

  return (
    <li
      className={`memory-row${isHot ? ' is-hot' : ''}${isDimmed ? ' is-dim' : ''}${row.isOrphan ? ' memory-row--orphan' : ''}`}
      style={{ '--row-color': row.color } as CSSProperties}
      data-owner={row.ownerKey}
    >
      <span className="memory-row__icon">
        {row.status === null ? (
          <span className="severity severity--caution">
            <SeverityIcon severity="caution" size={12} />
          </span>
        ) : (
          <StatusIcon status={row.status} size={12} />
        )}
      </span>
      <span className="memory-row__text">
        <span className="memory-row__name">{name}</span>
        <span className="memory-row__meta">{row.meta}</span>
      </span>
      <span className="memory-row__bytes">{formatBytes(row.bytes)}</span>
      <button
        type="button"
        className="memory-row__end"
        disabled={isBusy}
        title={row.isOrphan ? KILL_ORPHAN_TITLE : RETIRE_TITLE}
        aria-label={endButtonLabel(name)}
        onClick={requestEnd}
      >
        Beenden
      </button>
      {isConfirming && (
        <span className="memory-row__confirm" role="alert">
          <span>{confirmText}</span>
          <button type="button" className="memory-row__danger" disabled={isBusy} onClick={end}>
            {CONFIRM_ACTION}
          </button>
          <button
            type="button"
            className="memory-row__cancel"
            onClick={(): void => {
              setIsConfirming(false);
            }}
          >
            {CONFIRM_CANCEL}
          </button>
        </span>
      )}
      {error !== null && (
        <span className="memory-row__error" role="alert">
          {error}
        </span>
      )}
    </li>
  );
}
