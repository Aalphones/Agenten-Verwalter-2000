import { useMemo, useState } from 'react';
import type { ReactElement } from 'react';
import { Popover } from '@/components/Popover';
import { formatClock } from '@/features/context/formatTokens';
import { MemoryProcessRow } from '@/features/memory/MemoryProcessRow';
import { buildRows } from '@/features/memory/memoryModel';
import type { ProcessRow } from '@/features/memory/memoryModel';
import { CoinIcon } from '@/features/sessions-overview/MetricRing';
import { buildOverview, sortGroups } from '@/features/sessions-overview/overviewModel';
import type { OverviewModel, ProjectGroup } from '@/features/sessions-overview/overviewModel';
import {
  DEFAULT_SORT,
  FOOT_NOTE,
  LOAD_ERROR,
  NO_SESSIONS,
  ORPHANS_TITLE,
  OVERVIEW_TITLE,
  SORT_KEYS,
  SORT_LABEL,
  SORT_LABELS,
  activeLabel,
  formatRate,
  formatUsd,
} from '@/features/sessions-overview/overviewTexts';
import type { SortKey } from '@/features/sessions-overview/overviewTexts';
import { ProjectCard } from '@/features/sessions-overview/ProjectCard';
import { QuotaForecastBar } from '@/features/sessions-overview/QuotaForecastBar';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import type { SessionOverview } from '@/lib/bindings/SessionOverview';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { useSessionOverviewStore } from '@/stores/sessionOverview';
import './SessionsPopover.css';

const POPOVER_WIDTH = 420;

interface SessionsPopoverProps {
  projects: readonly ProjectSummary[];
  sessions: readonly SessionSummary[];
  overview: SessionOverview | null;
  details: MemoryDetails | null;
  error: string | null;
  reload: () => void;
}

/** Sessions-Fenster an der Session-Kachel: Prognose bis zum Reset und je Vorhaben eine Karte mit
 *  RAM, Kontext, Kosten und Kontingent-Anteil; aufgeklappt die einzelnen Sessions. */
export function SessionsPopover({
  projects,
  sessions,
  overview,
  details,
  error,
  reload,
}: SessionsPopoverProps): ReactElement {
  const closePopover = useSessionOverviewStore((state) => state.closePopover);
  const [sort, setSort] = useState<SortKey>(DEFAULT_SORT);
  const [hotKey, setHotKey] = useState<string | null>(null);

  const model: OverviewModel | null = useMemo(
    () => (overview === null ? null : buildOverview(overview, details, sessions, projects)),
    [overview, details, sessions, projects],
  );
  const groups: ProjectGroup[] = useMemo(
    () => (model === null ? [] : sortGroups(model.groups, sort)),
    [model, sort],
  );
  const orphans: ProcessRow[] = useMemo(
    () =>
      details === null ? [] : buildRows(details, sessions, projects).filter((row) => row.isOrphan),
    [details, sessions, projects],
  );

  function toggleHot(projectId: string): void {
    setHotKey((current: string | null) => (current === projectId ? null : projectId));
  }

  return (
    <Popover
      label={OVERVIEW_TITLE}
      placement="above"
      align="start"
      width={POPOVER_WIDTH}
      onClose={closePopover}
    >
      <div className="sessions-popover">
        <h2 className="sessions-popover__title">{OVERVIEW_TITLE}</h2>
        {error !== null && <p className="sessions-popover__error">{`${LOAD_ERROR}: ${error}`}</p>}
        {overview === null || model === null ? (
          error === null && <p className="sessions-popover__note">Lädt …</p>
        ) : (
          <>
            <dl className="sessions-popover__kpis">
              <Kpi label="Laufen" value={activeLabel(model.activeCount, model.respondingCount)} />
              <Kpi label="Kosten heute" value={formatUsd(model.totalUsd)} icon />
              <Kpi label="Tempo gerade" value={formatRate(model.totalUsdPerMin)} />
            </dl>
            {overview.forecast !== null && (
              <QuotaForecastBar
                forecast={overview.forecast}
                groups={model.groups}
                foreignShare={overview.foreignShare}
                hotKey={hotKey}
                onToggle={toggleHot}
              />
            )}
            <div className="sessions-popover__sort" role="group" aria-label={SORT_LABEL}>
              <span>{SORT_LABEL}</span>
              <span className="sessions-popover__seg">
                {SORT_KEYS.map((key: SortKey) => (
                  <button
                    key={key}
                    type="button"
                    aria-pressed={sort === key}
                    onClick={(): void => {
                      setSort(key);
                    }}
                  >
                    {SORT_LABELS[key]}
                  </button>
                ))}
              </span>
            </div>
            <ul className="sessions-popover__cards">
              {orphans.length > 0 && (
                <li className="sessions-popover__orphans">
                  <h3 className="sessions-popover__orphans-title">{ORPHANS_TITLE}</h3>
                  <ul className="sessions-popover__orphan-list">
                    {orphans.map((row: ProcessRow) => (
                      <MemoryProcessRow
                        key={row.key}
                        row={row}
                        isHot={false}
                        isDimmed={false}
                        onEnded={reload}
                      />
                    ))}
                  </ul>
                </li>
              )}
              {groups.map((group: ProjectGroup) => (
                <ProjectCard
                  key={group.projectId}
                  group={group}
                  sort={sort}
                  snapshot={details?.snapshot ?? null}
                  now={overview.computedAt}
                  isHot={hotKey === group.projectId}
                  isDimmed={hotKey !== null && hotKey !== group.projectId}
                  onEnded={reload}
                />
              ))}
            </ul>
            {groups.length === 0 && orphans.length === 0 && (
              <p className="sessions-popover__note">{NO_SESSIONS}</p>
            )}
            <div className="sessions-popover__foot">
              <span>{FOOT_NOTE}</span>
              <span>{`Stand ${formatClock(overview.computedAt)}`}</span>
            </div>
          </>
        )}
      </div>
    </Popover>
  );
}

interface KpiProps {
  label: string;
  value: string;
  icon?: boolean;
}

function Kpi({ label, value, icon = false }: KpiProps): ReactElement {
  return (
    <div className="sessions-popover__kpi">
      <dt>{label}</dt>
      <dd>
        {icon && <CoinIcon />}
        {value}
      </dd>
    </div>
  );
}
