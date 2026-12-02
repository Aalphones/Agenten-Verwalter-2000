import type { ReactElement } from 'react';
import { formatClock } from '@/features/context/formatTokens';
import { MetricRing } from '@/features/sessions-overview/MetricRing';
import {
  NO_VALUE,
  endedMeta,
  endedTitle,
  formatPercent,
  formatUsd,
} from '@/features/sessions-overview/overviewTexts';
import type { EndedSession } from '@/lib/bindings/EndedSession';

const JUST_NOW_MS = 60_000;

interface EndedRowProps {
  session: EndedSession;
  /** Zeitpunkt der Abfrage; entscheidet über „beendet gerade eben“. */
  now: number;
}

/** Eine heute beendete Session: gedämpft, mit Kosten und Anteil. */
export function EndedRow({ session, now }: EndedRowProps): ReactElement {
  return (
    <li
      className="ended-row"
      data-owner={session.projectId}
      title={endedTitle(session.model, session.runningMs)}
    >
      <span className="ended-row__dot" aria-hidden="true" />
      <span className="ended-row__text">
        <span className="ended-row__name">{session.name}</span>
        <span className="ended-row__meta">
          {endedMeta(
            formatClock(session.endedAt),
            session.model,
            now - session.endedAt < JUST_NOW_MS,
          )}
        </span>
      </span>
      <span className="ended-row__usd">{formatUsd(session.usd)}</span>
      <span className="ended-row__share">
        {session.quotaShare === null ? (
          NO_VALUE
        ) : (
          <>
            <MetricRing percent={session.quotaShare} isMuted />
            {formatPercent(session.quotaShare)}
          </>
        )}
      </span>
    </li>
  );
}
