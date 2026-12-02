import { useId, useState } from 'react';
import type { CSSProperties, ReactElement } from 'react';
import { StatusIcon } from '@/components/StatusIcon';
import { formatBytes } from '@/features/memory/formatBytes';
import { RamStick } from '@/features/memory/RamStick';
import { EndedRow } from '@/features/sessions-overview/EndedRow';
import { CoinIcon, MetricRing } from '@/features/sessions-overview/MetricRing';
import { sortActive, sortEnded } from '@/features/sessions-overview/overviewModel';
import type { ActiveSession, ProjectGroup } from '@/features/sessions-overview/overviewModel';
import {
  ACTIVE_TITLE,
  ENDED_TITLE,
  NO_VALUE,
  SHOW_LESS,
  formatPercent,
  formatRate,
  formatUsd,
  moreEndedLabel,
  projectSub,
  sectionSummary,
  showSessionsLabel,
} from '@/features/sessions-overview/overviewTexts';
import type { SortKey } from '@/features/sessions-overview/overviewTexts';
import { Metric, SessionCard } from '@/features/sessions-overview/SessionCard';
import type { EndedSession } from '@/lib/bindings/EndedSession';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';

const VISIBLE_ENDED = 5;

interface ProjectCardProps {
  group: ProjectGroup;
  sort: SortKey;
  snapshot: MemorySnapshot | null;
  now: number;
  isHot: boolean;
  isDimmed: boolean;
  onEnded: () => void;
}

/** Ein Vorhaben: Kopf, vier Messwerte, Fuß mit Zustandspunkten; aufgeklappt die Sessions. */
export function ProjectCard({
  group,
  sort,
  snapshot,
  now,
  isHot,
  isDimmed,
  onEnded,
}: ProjectCardProps): ReactElement {
  const [isExpanded, setIsExpanded] = useState<boolean>(false);
  const [isShowingAllEnded, setIsShowingAllEnded] = useState<boolean>(false);
  const nestedId: string = useId();
  const active: ActiveSession[] = sortActive(group.active, sort);
  const ended: EndedSession[] = sortEnded(group.ended, sort);
  const visibleEnded: EndedSession[] = isShowingAllEnded ? ended : ended.slice(0, VISIBLE_ENDED);
  const endedUsd: number = ended.reduce((sum: number, item: EndedSession) => sum + item.usd, 0);
  const endedShare: number | null = ended.some((item: EndedSession) => item.quotaShare !== null)
    ? ended.reduce((sum: number, item: EndedSession) => sum + (item.quotaShare ?? 0), 0)
    : null;
  const total: number = active.length + ended.length;

  return (
    <li
      className={`project-card${isHot ? ' is-hot' : ''}${isDimmed ? ' is-dim' : ''}`}
      style={{ '--project-color': group.color } as CSSProperties}
      data-owner={group.projectId}
    >
      <div className="project-card__head">
        <span className="project-card__dot" aria-hidden="true" />
        <span className="project-card__name">{group.name}</span>
        <span className="project-card__sub">
          {projectSub(active.length, ended.length, group.respondingCount)}
        </span>
      </div>
      <dl className="metrics">
        <Metric label="RAM">
          {active.length === 0 || snapshot === null ? (
            NO_VALUE
          ) : (
            <>
              <RamStick
                mini
                commitBytes={group.ramBytes}
                limitBytes={snapshot.limitBytes}
                ramBytes={group.ramBytes}
                swapBytes={0}
              />
              {formatBytes(group.ramBytes)}
            </>
          )}
        </Metric>
        <Metric label="Kontext max.">
          {active.length === 0 ? (
            NO_VALUE
          ) : (
            <>
              <MetricRing percent={group.maxContext} />
              {formatPercent(group.maxContext)}
            </>
          )}
        </Metric>
        <Metric label="Kosten">
          <CoinIcon />
          {formatUsd(group.usd)}
          {group.usdPerMin > 0 && (
            <span className="metrics__rate">{formatRate(group.usdPerMin)}</span>
          )}
        </Metric>
        <Metric label="Kontingent">
          {group.share === null ? (
            NO_VALUE
          ) : (
            <>
              <MetricRing percent={group.share} />
              {formatPercent(group.share)}
            </>
          )}
        </Metric>
      </dl>
      <div className="project-card__foot">
        <span className="project-card__states">
          {active.map((session: ActiveSession) => (
            <StatusIcon key={session.id} status={session.status} size={10} />
          ))}
          {ended.length > 0 && (
            <span className="project-card__ended">{`+ ${String(ended.length)} beendet`}</span>
          )}
        </span>
        {total > 0 && (
          <button
            type="button"
            className="project-card__more"
            aria-expanded={isExpanded}
            aria-controls={nestedId}
            onClick={(): void => {
              setIsExpanded((current: boolean) => !current);
            }}
          >
            {isExpanded ? SHOW_LESS : showSessionsLabel(total)}
            <svg
              width="10"
              height="10"
              viewBox="0 0 10 10"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.4"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="M2 3.5 5 6.5 8 3.5" />
            </svg>
          </button>
        )}
      </div>
      {isExpanded && (
        <div className="project-card__nested" id={nestedId}>
          {active.length > 0 && (
            <section aria-label={ACTIVE_TITLE}>
              <h4 className="project-card__label">
                {ACTIVE_TITLE}
                <span>{String(active.length)}</span>
              </h4>
              <ul className="project-card__list">
                {active.map((session: ActiveSession) => (
                  <SessionCard
                    key={session.id}
                    session={session}
                    snapshot={snapshot}
                    onEnded={onEnded}
                  />
                ))}
              </ul>
            </section>
          )}
          {ended.length > 0 && (
            <section aria-label={ENDED_TITLE}>
              <h4 className="project-card__label">
                {ENDED_TITLE}
                <span>{sectionSummary(ended.length, endedUsd, endedShare)}</span>
              </h4>
              <ul className="project-card__list">
                {visibleEnded.map((session: EndedSession) => (
                  <EndedRow key={session.sessionId} session={session} now={now} />
                ))}
              </ul>
              {ended.length > VISIBLE_ENDED && (
                <button
                  type="button"
                  className="project-card__more-ended"
                  onClick={(): void => {
                    setIsShowingAllEnded((current: boolean) => !current);
                  }}
                >
                  {isShowingAllEnded ? SHOW_LESS : moreEndedLabel(ended.length - VISIBLE_ENDED)}
                </button>
              )}
            </section>
          )}
        </div>
      )}
    </li>
  );
}
