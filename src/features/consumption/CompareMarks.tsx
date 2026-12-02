import { useState, type ReactElement } from 'react';
import { createPortal } from 'react-dom';
import { Dialog } from '@/components/Dialog';
import type { Effect } from '@/lib/bindings/Effect';
import { addConsumptionMark } from '@/lib/consumption';
import { commandErrorText } from '@/lib/errors';
import type { NumberedMark } from './CompareChart';
import { ConsumptionHelp } from './ConsumptionHelp';
import {
  HELP_CHANGE,
  HELP_EFFECT,
  MARKS_ADD_LABEL,
  MARKS_CANCEL_LABEL,
  MARKS_COLUMN_AFTER,
  MARKS_COLUMN_BEFORE,
  MARKS_COLUMN_CHANGE,
  MARKS_COLUMN_EFFECT,
  MARKS_COLUMN_MARK,
  MARKS_COLUMN_N,
  MARKS_DATE_LABEL,
  MARKS_DIALOG_TITLE,
  MARKS_EMPTY_TEXT,
  MARKS_HAND_LABEL,
  MARKS_NOTE,
  MARKS_REMOVED_TEXT,
  MARKS_REMOVE_LABEL,
  MARKS_SAVE_FAILED,
  MARKS_SAVE_LABEL,
  MARKS_TEXT_LABEL,
  MARKS_TOO_FEW,
  MARKS_UNDO_LABEL,
  marksHeading,
  trendMetricLabel,
} from './compareTexts';
import { formatDelta, formatTokens, formatTrendValue } from './formatConsumption';
import { useMarkRemoval } from './useMarkRemoval';

const DIALOG_TITLE_ID = 'compare-mark-title';
const KIND_HAND = 'hand';
const DASH = '–';

function dayLabel(date: string): string {
  const parts: string[] = date.split('-');
  return `${parts[2] ?? ''}.${parts[1] ?? ''}.`;
}

function todayIso(): string {
  const now: Date = new Date();
  const month: string = String(now.getMonth() + 1).padStart(2, '0');
  const day: string = String(now.getDate()).padStart(2, '0');
  return `${String(now.getFullYear())}-${month}-${day}`;
}

function changeText(entry: NumberedMark): string | null {
  const { fromTokens, toTokens } = entry.mark;
  if (fromTokens === null || toTokens === null) {
    return null;
  }
  return `${formatTokens(fromTokens)} → ${formatTokens(toTokens)}`;
}

interface MarkDialogProps {
  onClose: () => void;
  onSaved: () => void;
}

function MarkDialog({ onClose, onSaved }: MarkDialogProps): ReactElement {
  const [date, setDate] = useState<string>(todayIso);
  const [text, setText] = useState<string>('');
  const [isSaving, setIsSaving] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);
  const canSave: boolean = text.trim().length > 0 && date.length > 0 && !isSaving;

  const save = (): void => {
    if (!canSave) {
      return;
    }
    setIsSaving(true);
    addConsumptionMark(date, text.trim())
      .then((): void => {
        onSaved();
      })
      .catch((reason: unknown): void => {
        setError(`${MARKS_SAVE_FAILED}: ${commandErrorText(reason)}`);
        setIsSaving(false);
      });
  };

  return (
    <Dialog labelledBy={DIALOG_TITLE_ID} className="compare-dialog" onClose={onClose}>
      <h3 id={DIALOG_TITLE_ID} className="compare-dialog__title">
        {MARKS_DIALOG_TITLE}
      </h3>
      <label className="compare-dialog__field">
        <span className="compare-dialog__label">{MARKS_DATE_LABEL}</span>
        <input
          type="date"
          className="compare-dialog__input"
          value={date}
          onChange={(event): void => {
            setDate(event.target.value);
          }}
        />
      </label>
      <label className="compare-dialog__field">
        <span className="compare-dialog__label">{MARKS_TEXT_LABEL}</span>
        <input
          type="text"
          className="compare-dialog__input"
          value={text}
          onChange={(event): void => {
            setText(event.target.value);
          }}
          onKeyDown={(event): void => {
            if (event.key === 'Enter') {
              save();
            }
          }}
        />
      </label>
      {error === null ? null : (
        <p className="compare-dialog__error" role="alert">
          {error}
        </p>
      )}
      <div className="compare-dialog__actions">
        <button type="button" className="consumption__button" onClick={onClose}>
          {MARKS_CANCEL_LABEL}
        </button>
        <button
          type="button"
          className="consumption__button compare__button--primary"
          disabled={!canSave}
          onClick={save}
        >
          {MARKS_SAVE_LABEL}
        </button>
      </div>
    </Dialog>
  );
}

function EffectCell({ effect }: { effect: Effect | undefined }): ReactElement {
  if (effect === undefined || effect.delta === null) {
    return <span className="consumption__muted">{MARKS_TOO_FEW}</span>;
  }
  const className: string =
    effect.delta < 0
      ? 'compare__effect compare__effect--down'
      : 'compare__effect compare__effect--up';
  return <span className={className}>{formatDelta(effect.delta)}</span>;
}

interface CompareMarksProps {
  marks: readonly NumberedMark[];
  metric: string;
  onChanged: () => void;
}

export function CompareMarks({ marks, metric, onChanged }: CompareMarksProps): ReactElement {
  const [isDialogOpen, setIsDialogOpen] = useState<boolean>(false);
  const removal = useMarkRemoval(onChanged);
  const shown: NumberedMark[] = marks.filter(
    (entry: NumberedMark): boolean =>
      entry.mark.id === null || Number(entry.mark.id) !== removal.pendingId,
  );

  return (
    <>
      <div className="compare__marks-head">
        <span className="compare__marks-heading">{marksHeading(trendMetricLabel(metric))}</span>
        <button
          type="button"
          className="consumption__button"
          onClick={(): void => {
            setIsDialogOpen(true);
          }}
        >
          {MARKS_ADD_LABEL}
        </button>
      </div>
      {shown.length === 0 ? (
        <p className="consumption__note">{MARKS_EMPTY_TEXT}</p>
      ) : (
        <div className="consumption__table-wrap">
          <table className="consumption__table compare__marks">
            <thead>
              <tr>
                <th>{MARKS_COLUMN_MARK}</th>
                <th>
                  {MARKS_COLUMN_CHANGE}
                  <ConsumptionHelp text={HELP_CHANGE} />
                </th>
                <th className="consumption__num">{MARKS_COLUMN_BEFORE}</th>
                <th className="consumption__num">{MARKS_COLUMN_N}</th>
                <th className="consumption__num">{MARKS_COLUMN_AFTER}</th>
                <th className="consumption__num">{MARKS_COLUMN_N}</th>
                <th className="consumption__num">
                  {MARKS_COLUMN_EFFECT}
                  <ConsumptionHelp text={HELP_EFFECT} />
                </th>
                <th />
              </tr>
            </thead>
            <tbody>
              {shown.map((entry: NumberedMark): ReactElement => {
                const effect: Effect | undefined = entry.mark.effects.find(
                  (candidate: Effect): boolean => candidate.metric === metric,
                );
                const change: string | null = changeText(entry);
                const isHand: boolean = entry.mark.kind === KIND_HAND;
                const handId: number | null = entry.mark.id === null ? null : Number(entry.mark.id);
                return (
                  <tr key={`${entry.mark.date}-${String(entry.number)}`}>
                    <td className="compare__c-mark">
                      <span className="compare__mark-id">
                        {entry.number} · {dayLabel(entry.mark.date)}
                      </span>{' '}
                      {entry.mark.label}
                    </td>
                    <td>
                      {change === null || isHand ? (
                        <span className="consumption__muted">{MARKS_HAND_LABEL}</span>
                      ) : (
                        <span className="compare__change">{change}</span>
                      )}
                    </td>
                    <td className="consumption__num" data-label={MARKS_COLUMN_BEFORE}>
                      {effect === undefined ? DASH : formatTrendValue(metric, effect.beforeMedian)}
                    </td>
                    <td className="consumption__num" data-label={MARKS_COLUMN_N}>
                      {effect === undefined ? DASH : effect.beforeN}
                    </td>
                    <td className="consumption__num" data-label={MARKS_COLUMN_AFTER}>
                      {effect === undefined ? DASH : formatTrendValue(metric, effect.afterMedian)}
                    </td>
                    <td className="consumption__num" data-label={MARKS_COLUMN_N}>
                      {effect === undefined ? DASH : effect.afterN}
                    </td>
                    <td className="consumption__num compare__c-effect">
                      <EffectCell effect={effect} />
                    </td>
                    <td className="compare__c-remove">
                      {isHand && handId !== null ? (
                        <button
                          type="button"
                          className="compare__remove"
                          title={MARKS_REMOVE_LABEL}
                          aria-label={MARKS_REMOVE_LABEL}
                          onClick={(): void => {
                            removal.request(handId);
                          }}
                        >
                          ×
                        </button>
                      ) : null}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      <p className="consumption__note">{MARKS_NOTE}</p>
      {isDialogOpen ? (
        <MarkDialog
          onClose={(): void => {
            setIsDialogOpen(false);
          }}
          onSaved={(): void => {
            setIsDialogOpen(false);
            onChanged();
          }}
        />
      ) : null}
      {removal.canUndo
        ? createPortal(
            <div className="compare-toast" role="status">
              <span>{MARKS_REMOVED_TEXT}</span>
              <button type="button" className="compare-toast__undo" onClick={removal.undo}>
                {MARKS_UNDO_LABEL}
              </button>
            </div>,
            document.body,
          )
        : null}
    </>
  );
}
