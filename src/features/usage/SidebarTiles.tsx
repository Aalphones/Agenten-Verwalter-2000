import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatClock } from '@/features/context/formatTokens';
import { MemoryPopover } from '@/features/memory/MemoryPopover';
import { RamStick } from '@/features/memory/RamStick';
import { useMemory } from '@/features/memory/useMemory';
import { RobotIcon } from '@/features/sessions-overview/MetricRing';
import { activeIds } from '@/features/sessions-overview/overviewModel';
import { limitTileTitle, tileTitle } from '@/features/sessions-overview/overviewTexts';
import { SessionsPopover } from '@/features/sessions-overview/SessionsPopover';
import { useSessionOverview } from '@/features/sessions-overview/useSessionOverview';
import { GaugeIcon } from '@/features/usage/GaugeIcon';
import { UsagePopover } from '@/features/usage/UsagePopover';
import { useUsage } from '@/features/usage/useUsage';
import { formatResetAt } from '@/features/usage/usageTexts';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import type { QuotaForecast } from '@/lib/bindings/QuotaForecast';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { UsageLimit } from '@/lib/bindings/UsageLimit';
import type { UsageOverview } from '@/lib/bindings/UsageOverview';
import type { UsageStatus } from '@/lib/bindings/UsageStatus';
import { formatGigabytes, memorySeverityOf } from '@/lib/memory';
import { severityOf } from '@/lib/severity';
import type { Severity } from '@/lib/severity';
import { useMemoryStore } from '@/stores/memory';
import { useSessionOverviewStore } from '@/stores/sessionOverview';
import { useSettingsStore } from '@/stores/settings';
import './SidebarTiles.css';

const SESSION_LIMIT_KIND = 'session';
const FULL_PERCENT = 100;
const QUOTA_TITLE = 'Claude-Kontingent (5-Stunden-Fenster) — Klick zeigt Claude, Codex und Gemini';

interface SidebarTilesProps {
  projects: readonly ProjectSummary[];
  sessions: readonly SessionSummary[];
}

/** Kachel-Leiste im Fuß der Seitenleiste: Kontingent als Tacho, daneben bei eingeschalteter
 *  Speicheranzeige und vorhandener Messung der Speicher als RAM-Riegel. Das Kontingent gilt dem
 *  Konto, nicht einer Session. */
export function SidebarTiles({ projects, sessions }: SidebarTilesProps): ReactElement {
  const isMemoryDisplayOn: boolean = useSettingsStore(
    (state) => state.settings?.memoryDisplay ?? false,
  );
  const isMemoryPopoverOpen: boolean = useMemoryStore((state) => state.isPopoverOpen);
  const closeMemoryPopover = useMemoryStore((state) => state.closePopover);
  const memory: MemorySnapshot | null = useMemory(isMemoryDisplayOn);
  const isOverviewOn: boolean = useSettingsStore(
    (state) => state.settings?.sessionOverview ?? false,
  );
  const isOverviewOpen: boolean = useSessionOverviewStore((state) => state.isPopoverOpen);
  const closeOverview = useSessionOverviewStore((state) => state.closePopover);
  const { overview, details, error, reload } = useSessionOverview(isOverviewOn);
  const tileCount: number = 1 + (memory === null ? 0 : 1) + (isOverviewOn ? 1 : 0);

  useEffect(() => {
    // Ohne Kachel (Anzeige aus, keine Messung) darf kein offenes Fenster zurückbleiben.
    if (memory === null && isMemoryPopoverOpen) {
      closeMemoryPopover();
    }
  }, [memory, isMemoryPopoverOpen, closeMemoryPopover]);

  useEffect(() => {
    if (!isOverviewOn && isOverviewOpen) {
      closeOverview();
    }
  }, [isOverviewOn, isOverviewOpen, closeOverview]);

  return (
    <div
      className="sidebar-tiles"
      style={{ gridTemplateColumns: `repeat(${String(tileCount)}, minmax(0, 1fr))` }}
    >
      <QuotaTile isAlone={tileCount === 1} forecast={overview?.forecast ?? null} />
      {memory !== null && <MemoryTile memory={memory} />}
      {isOverviewOn && <SessionsTile count={activeIds(overview, details).size} reload={reload} />}
      {memory !== null && isMemoryPopoverOpen && (
        <MemoryPopover projects={projects} sessions={sessions} />
      )}
      {isOverviewOn && isOverviewOpen && (
        <SessionsPopover
          projects={projects}
          sessions={sessions}
          overview={overview}
          details={details}
          error={error}
          reload={reload}
        />
      )}
    </div>
  );
}

interface SessionsTileProps {
  count: number;
  reload: () => void;
}

function SessionsTile({ count, reload }: SessionsTileProps): ReactElement {
  const isOpen: boolean = useSessionOverviewStore((state) => state.isPopoverOpen);
  const togglePopover = useSessionOverviewStore((state) => state.togglePopover);

  return (
    <button
      type="button"
      className="sidebar-tile severity severity--none"
      aria-label={`Sessions ${String(count)}`}
      aria-expanded={isOpen}
      title={tileTitle(count)}
      onClick={(): void => {
        if (!isOpen) {
          reload();
        }
        togglePopover();
      }}
    >
      <RobotIcon />
      <span className="sidebar-tile__value">{String(count)}</span>
    </button>
  );
}

interface QuotaTileProps {
  isAlone: boolean;
  forecast: QuotaForecast | null;
}

function QuotaTile({ isAlone, forecast }: QuotaTileProps): ReactElement {
  const [isOpen, setIsOpen] = useState<boolean>(false);
  const overview: UsageOverview | null = useUsage(isOpen);
  const status: UsageStatus | null = overview?.claude ?? null;
  // Beim Einhängen festgehalten; der Reset-Zeitpunkt im Tooltip braucht keine Sekundengenauigkeit.
  const [now] = useState<number>(() => Date.now());
  const sessionLimit: UsageLimit | undefined = status?.snapshot?.limits.find(
    (limit: UsageLimit) => limit.kind === SESSION_LIMIT_KIND,
  );
  const percent: number = sessionLimit?.percent ?? 0;
  const severity: Severity = severityOf(percent);
  const resetAt: string | null =
    sessionLimit?.resetsAt == null ? null : formatResetAt(sessionLimit.resetsAt, now);
  const title: string = resetAt === null ? QUOTA_TITLE : `${QUOTA_TITLE}\nZurückgesetzt ${resetAt}`;

  return (
    <>
      <button
        type="button"
        className={`sidebar-tile severity severity--${sessionLimit === undefined ? 'none' : severity}${isAlone ? ' sidebar-tile--single' : ''}`}
        aria-expanded={isOpen}
        aria-label={sessionLimit === undefined ? 'Kontingent' : `Kontingent ${String(percent)} %`}
        title={title}
        onClick={(): void => {
          setIsOpen((current: boolean) => !current);
        }}
      >
        <GaugeIcon percent={percent} />
        {sessionLimit !== undefined && (
          <>
            {isAlone && <span className="sidebar-tile__name">Kontingent</span>}
            {isAlone && (
              <span className="sidebar-tile__bar">
                <span
                  className="sidebar-tile__fill"
                  style={{ width: `${String(Math.min(percent, FULL_PERCENT))}%` }}
                />
              </span>
            )}
            <span className="sidebar-tile__value">{`${String(percent)} %`}</span>
            {forecast?.kind === 'critical' && forecast.hitsLimitAt !== null && (
              <span
                className="sidebar-tile__alert severity severity--critical"
                title={limitTileTitle(formatClock(forecast.hitsLimitAt))}
              >
                <SeverityIcon severity="critical" size={12} />
              </span>
            )}
          </>
        )}
      </button>
      {isOpen && (
        <UsagePopover
          overview={overview}
          onClose={(): void => {
            setIsOpen(false);
          }}
        />
      )}
    </>
  );
}

interface MemoryTileProps {
  memory: MemorySnapshot;
}

function MemoryTile({ memory }: MemoryTileProps): ReactElement {
  const isOpen: boolean = useMemoryStore((state) => state.isPopoverOpen);
  const togglePopover = useMemoryStore((state) => state.togglePopover);
  const severity: Severity = memorySeverityOf(memory.percent);
  const usageLabel: string = memory.countsReserved ? 'zugesagt' : 'belegt';
  const title = `Speicher: ${formatGigabytes(memory.commitBytes)} von ${formatGigabytes(memory.limitBytes)} ${usageLabel} (RAM + Auslagerung) — Klick für Details`;

  return (
    <button
      type="button"
      className={`sidebar-tile severity severity--${severity}`}
      aria-label={`Speicher ${String(memory.percent)} %`}
      aria-expanded={isOpen}
      title={title}
      onClick={togglePopover}
    >
      <RamStick
        commitBytes={memory.commitBytes}
        limitBytes={memory.limitBytes}
        ramBytes={memory.ramUsedBytes}
        swapBytes={memory.swapUsedBytes}
      />
      <span className="sidebar-tile__value">{`${String(memory.percent)} %`}</span>
    </button>
  );
}
