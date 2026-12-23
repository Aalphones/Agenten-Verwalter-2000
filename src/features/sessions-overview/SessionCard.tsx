import { useState } from 'react';
import type { ReactElement, ReactNode } from 'react';
import { SnowflakeIcon } from '@/components/SnowflakeIcon';
import { StatusIcon } from '@/components/StatusIcon';
import { formatBytes } from '@/features/memory/formatBytes';
import {
  CONFIRM_ACTION,
  CONFIRM_BACKGROUND,
  CONFIRM_CANCEL,
  CONFIRM_RUNNING,
  RETIRE_TITLE,
  endButtonLabel,
} from '@/features/memory/memoryTexts';
import { RamStick } from '@/features/memory/RamStick';
import {
  ClockIcon,
  CoinIcon,
  FlameIcon,
  MetricRing,
  PowerIcon,
} from '@/features/sessions-overview/MetricRing';
import type { ActiveSession } from '@/features/sessions-overview/overviewModel';
import {
  CACHE_COLD_TITLE,
  NO_VALUE,
  RETIRE_LABEL,
  cacheWarmText,
  cacheWarmTitle,
  formatPercent,
  formatRate,
  formatRuntime,
  formatUsd,
} from '@/features/sessions-overview/overviewTexts';
import { ENGINE_LABELS, isTranslatorMode } from '@/lib/agentChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import { commandErrorText } from '@/lib/errors';
import { effortLabel, localModelLabel, modelName } from '@/lib/labels';
import { retireAgent } from '@/lib/sessions';

const DOT_COUNT = 3;
const EFFORT_DOTS: Record<Effort, number> = { low: 1, medium: 1, high: 2, xhigh: 3, max: 3 };

interface SessionCardProps {
  session: ActiveSession;
  /** Grenze und Anteile der Messung für den Mini-Riegel; `null` ohne Messung. */
  snapshot: MemorySnapshot | null;
  onEnded: () => void;
}

/** Eine Session mit laufendem Agenten: Zustand, Messwerte, Zwischenspeicher, Modell, Laufzeit.
 *  „Ausschalten“ fragt vorher nach, wenn eine Antwort oder Hintergrund-Aufgabe läuft. */
export function SessionCard({ session, snapshot, onEnded }: SessionCardProps): ReactElement {
  const [isConfirming, setIsConfirming] = useState<boolean>(false);
  const [isBusy, setIsBusy] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  function end(): void {
    setIsBusy(true);
    setError(null);
    retireAgent(session.id)
      .then(() => {
        setIsConfirming(false);
        onEnded();
      })
      .catch((reason: unknown) => {
        setError(commandErrorText(reason));
      })
      .finally(() => {
        setIsBusy(false);
      });
  }

  function requestEnd(): void {
    if (session.isBusy || session.isBackground) {
      setIsConfirming(true);
    } else {
      end();
    }
  }

  const confirmText: string = [
    session.isBusy ? CONFIRM_RUNNING : null,
    session.isBackground ? CONFIRM_BACKGROUND : null,
  ]
    .filter((part: string | null): part is string => part !== null)
    .join(' ');

  return (
    <li className="session-card" data-owner={session.projectId}>
      <div className="session-card__head">
        <StatusIcon status={session.status} size={12} />
        <span className="session-card__text">
          <span className="session-card__name">{session.name}</span>
          <span className="session-card__state">{session.stateText}</span>
        </span>
        <button
          type="button"
          className="sessions-popover__button session-card__end"
          disabled={isBusy}
          title={RETIRE_TITLE}
          aria-label={endButtonLabel(session.name)}
          onClick={requestEnd}
        >
          <PowerIcon />
          {RETIRE_LABEL}
        </button>
      </div>
      {isConfirming && (
        <div className="session-card__confirm" role="alert">
          <span>{confirmText}</span>
          <button
            type="button"
            className="sessions-popover__button sessions-popover__button--danger"
            disabled={isBusy}
            onClick={end}
          >
            {CONFIRM_ACTION}
          </button>
          <button
            type="button"
            className="sessions-popover__button"
            onClick={(): void => {
              setIsConfirming(false);
            }}
          >
            {CONFIRM_CANCEL}
          </button>
        </div>
      )}
      {error !== null && (
        <p className="session-card__error" role="alert">
          {error}
        </p>
      )}
      <dl className="metrics">
        <Metric label="RAM">
          {session.ramBytes === null || snapshot === null ? (
            NO_VALUE
          ) : (
            <>
              <RamStick
                mini
                commitBytes={session.ramBytes}
                limitBytes={snapshot.limitBytes}
                ramBytes={session.ramBytes}
                swapBytes={0}
              />
              {formatBytes(session.ramBytes)}
            </>
          )}
        </Metric>
        <Metric label="Kontext">
          <MetricRing percent={session.contextPercent} />
          {formatPercent(session.contextPercent)}
        </Metric>
        <Metric label="Kosten">
          {session.usd === null ? (
            NO_VALUE
          ) : (
            <>
              <CoinIcon />
              {formatUsd(session.usd)}
            </>
          )}
          {session.usdPerMin > 0 && (
            <span className="metrics__rate">{formatRate(session.usdPerMin)}</span>
          )}
        </Metric>
        <Metric label="Kontingent">
          {session.quotaShare === null ? (
            NO_VALUE
          ) : (
            <>
              <MetricRing percent={session.quotaShare} />
              {formatPercent(session.quotaShare)}
            </>
          )}
        </Metric>
      </dl>
      <div className="session-card__foot">
        <CacheBadge session={session} />
        <ModelBadge session={session} />
        <span className="session-card__runtime" title="Laufzeit der Session">
          <ClockIcon />
          {formatRuntime(session.runningMs)}
        </span>
      </div>
    </li>
  );
}

interface MetricProps {
  label: string;
  children: ReactNode;
}

export function Metric({ label, children }: MetricProps): ReactElement {
  return (
    <div className="metrics__item">
      <dt className="metrics__label">{label}</dt>
      <dd className="metrics__value">{children}</dd>
    </div>
  );
}

function CacheBadge({ session }: { session: ActiveSession }): ReactElement | null {
  const state = session.cache;
  if (state === null) {
    return null;
  }
  if (state.kind === 'warm') {
    return (
      <span
        className="session-card__cache session-card__cache--warm"
        title={cacheWarmTitle(state.minutesLeft)}
      >
        <FlameIcon />
        {cacheWarmText(state.minutesLeft)}
      </span>
    );
  }
  return (
    <span className="session-card__cache session-card__cache--cold" title={CACHE_COLD_TITLE}>
      <SnowflakeIcon size={14} />
      kalt
    </span>
  );
}

function ModelBadge({ session }: { session: ActiveSession }): ReactElement {
  const summary = session.summary;
  const isClaude: boolean = summary.operatingMode === 'claude';
  const name: string = isClaude
    ? modelName(summary.model)
    : isTranslatorMode(summary.operatingMode)
      ? (summary.agentModel ?? ENGINE_LABELS[summary.operatingMode])
      : localModelLabel(summary.localModel);
  const filled: number = EFFORT_DOTS[summary.effort];
  const title: string = isClaude ? `${name} · Denkaufwand ${effortLabel(summary.effort)}` : name;
  return (
    <span className="session-card__model" title={title}>
      {name}
      {isClaude && (
        <span className="session-card__effort" aria-hidden="true">
          {Array.from({ length: DOT_COUNT }, (_: unknown, index: number) => (
            <i key={index} className={index < filled ? 'is-on' : undefined} />
          ))}
        </span>
      )}
    </span>
  );
}
