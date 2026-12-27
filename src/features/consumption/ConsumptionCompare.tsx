import { useCallback, useMemo, useRef, useState, type ReactElement } from 'react';
import { useSessionsStore } from '@/stores/sessions';
import type { CompareView } from '@/lib/bindings/CompareView';
import type { MarkEffect } from '@/lib/bindings/MarkEffect';
import type { MetricSeries } from '@/lib/bindings/MetricSeries';
import { CloudConsumption } from './CloudConsumption';
import { CompareChart, type NumberedMark } from './CompareChart';
import { CompareFilters } from './CompareFilters';
import { CompareMarks } from './CompareMarks';
import { CompareSkills } from './CompareSkills';
import { ConsumptionHelp } from './ConsumptionHelp';
import { CurveIcon, GearIcon, OverviewIcon, ReceiptIcon, RepeatIcon } from './ConsumptionIcons';
import {
  COMPARE_CLOSE_LABEL,
  COMPARE_CLOSE_TITLE,
  COMPARE_EMPTY_TEXT,
  COMPARE_ERROR_TITLE,
  COMPARE_KPI_MEDIAN_CALL,
  COMPARE_KPI_MEDIAN_START,
  COMPARE_KPI_MEDIAN_USD,
  COMPARE_KPI_OPUS,
  COMPARE_KPI_SESSIONS,
  COMPARE_KPI_USD,
  COMPARE_LOADING_TITLE,
  COMPARE_RETRY_LABEL,
  COMPARE_SECTION_MARKS,
  COMPARE_SECTION_OVERVIEW,
  COMPARE_SECTION_SKILLS,
  COMPARE_SECTION_TREND,
  COMPARE_TITLE,
  COMPARE_TOC_LABEL,
  HELP_COMPARE_SESSIONS,
  HELP_COMPARE_USD,
  TREND_METRICS,
  TREND_METRIC_LABEL,
  backfillText,
  compareSinceText,
  type TrendMetric,
} from './compareTexts';
import {
  formatCents,
  formatClock,
  formatCount,
  formatShare,
  formatTokens,
  formatUsd,
} from './formatConsumption';
import { useConsumptionCompare } from './useConsumptionCompare';
import './ConsumptionView.css';
import './ConsumptionCompare.css';

const SECTION_ID_PREFIX = 'compare-section-';
const ACTIVE_OFFSET = 72;
const DEFAULT_METRIC = 'usd';
const CLOUD_FILTER_NOTE =
  'Die Cloud-Zahlen folgen nur dem Zeitraum, nicht den Filtern für Stufe und Modell.';
const CLOUD_EMPTY_TEXT = 'Keine Cloud-Anfragen im Zeitraum.';

type SectionKey = 'overview' | 'trend' | 'marks' | 'skills';

interface SectionEntry {
  key: SectionKey;
  label: string;
  icon: ReactElement;
}

const SECTIONS: readonly SectionEntry[] = [
  { key: 'overview', label: COMPARE_SECTION_OVERVIEW, icon: <OverviewIcon /> },
  { key: 'trend', label: COMPARE_SECTION_TREND, icon: <CurveIcon /> },
  { key: 'marks', label: COMPARE_SECTION_MARKS, icon: <RepeatIcon /> },
  { key: 'skills', label: COMPARE_SECTION_SKILLS, icon: <GearIcon /> },
];

function sinceDate(view: CompareView): string | null {
  let earliest: string | null = null;
  for (const series of view.series) {
    const first: string | undefined = series.points[0]?.weekStart;
    if (first !== undefined && (earliest === null || first < earliest)) {
      earliest = first;
    }
  }
  if (earliest === null) {
    return null;
  }
  const parts: string[] = earliest.split('-');
  return `${parts[2] ?? ''}.${parts[1] ?? ''}.${parts[0] ?? ''}`;
}

function numberedMarks(marks: readonly MarkEffect[]): NumberedMark[] {
  return [...marks]
    .sort((left: MarkEffect, right: MarkEffect): number => left.date.localeCompare(right.date))
    .map((mark: MarkEffect, index: number): NumberedMark => ({ number: index + 1, mark }));
}

interface KpiProps {
  label: string;
  value: string;
  help?: string;
}

function Kpi({ label, value, help }: KpiProps): ReactElement {
  return (
    <div className="consumption__kpi">
      <div className="consumption__kpi-value">{value}</div>
      <div className="consumption__kpi-label">
        {label}
        {help === undefined ? null : <ConsumptionHelp text={help} />}
      </div>
    </div>
  );
}

interface ConsumptionCompareProps {
  onClose: () => void;
}

export function ConsumptionCompare({ onClose }: ConsumptionCompareProps): ReactElement {
  const filter = useSessionsStore((state) => state.compareFilter);
  const setFilter = useSessionsStore((state) => state.setCompareFilter);
  const { view, error, isLoading, backfill, reload } = useConsumptionCompare(filter);
  const scrollRef = useRef<HTMLDivElement>(null);
  const [activeKey, setActiveKey] = useState<SectionKey>('overview');
  const [metric, setMetric] = useState<string>(DEFAULT_METRIC);

  const marks: NumberedMark[] = useMemo(
    (): NumberedMark[] => numberedMarks(view?.marks ?? []),
    [view],
  );

  const updateActive = useCallback((): void => {
    const container: HTMLDivElement | null = scrollRef.current;
    if (container === null) {
      return;
    }
    const nodes: HTMLElement[] = Array.from(
      container.querySelectorAll<HTMLElement>('[data-section]'),
    );
    const reached: HTMLElement[] = nodes.filter(
      (node: HTMLElement): boolean =>
        node.offsetTop - container.offsetTop <= container.scrollTop + ACTIVE_OFFSET,
    );
    const last: HTMLElement | undefined = reached[reached.length - 1];
    if (last !== undefined) {
      setActiveKey(last.dataset['section'] as SectionKey);
    }
  }, []);

  const jumpTo = (key: SectionKey): void => {
    document
      .getElementById(`${SECTION_ID_PREFIX}${key}`)
      ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  };

  function renderBody(data: CompareView): ReactElement {
    const series: MetricSeries | undefined = data.series.find(
      (entry: MetricSeries): boolean => entry.metric === metric,
    );
    const since: string | null = sinceDate(data);
    const clock: string | null =
      data.backfill.lastAt === null ? null : formatClock(data.backfill.lastAt);
    return (
      <div className="consumption__layout">
        <nav className="consumption__toc" aria-label={COMPARE_TOC_LABEL}>
          {SECTIONS.map((entry: SectionEntry): ReactElement => (
            <button
              key={entry.key}
              type="button"
              className="consumption__toc-link"
              aria-current={activeKey === entry.key ? 'true' : undefined}
              title={entry.label}
              onClick={(): void => {
                jumpTo(entry.key);
              }}
            >
              {entry.icon}
              <span className="consumption__toc-label">{entry.label}</span>
            </button>
          ))}
        </nav>
        <div
          className={isLoading ? 'consumption__sections compare__stale' : 'consumption__sections'}
        >
          <section
            id={`${SECTION_ID_PREFIX}overview`}
            data-section="overview"
            className="consumption__section"
          >
            <div className="compare__section-head">
              <h2 className="consumption__heading">{COMPARE_SECTION_OVERVIEW}</h2>
              {since === null ? null : (
                <span className="compare__since">
                  {compareSinceText(data.sessions, since, clock)}
                </span>
              )}
            </div>
            <CompareFilters filter={filter} onChange={setFilter} />
            {data.sessions === 0 ? (
              <p className="consumption__note">{COMPARE_EMPTY_TEXT}</p>
            ) : (
              <div className="consumption__kpis">
                <Kpi
                  label={COMPARE_KPI_SESSIONS}
                  value={formatCount(data.sessions)}
                  help={HELP_COMPARE_SESSIONS}
                />
                <Kpi
                  label={COMPARE_KPI_USD}
                  value={formatUsd(data.kpis.usdSum)}
                  help={HELP_COMPARE_USD}
                />
                <Kpi label={COMPARE_KPI_MEDIAN_USD} value={formatUsd(data.kpis.medianUsd)} />
                <Kpi
                  label={COMPARE_KPI_MEDIAN_CALL}
                  value={formatCents(data.kpis.medianUsdPerCall)}
                />
                <Kpi label={COMPARE_KPI_MEDIAN_START} value={formatTokens(data.kpis.medianStart)} />
                <Kpi label={COMPARE_KPI_OPUS} value={formatShare(data.kpis.opusShare)} />
              </div>
            )}
            <p className="consumption__note">{CLOUD_FILTER_NOTE}</p>
            <CloudConsumption
              scope={{ kind: 'all', rangeDays: filter.rangeDays }}
              emptyText={CLOUD_EMPTY_TEXT}
            />
          </section>
          <section
            id={`${SECTION_ID_PREFIX}trend`}
            data-section="trend"
            className="consumption__section"
          >
            <h2 className="consumption__heading">{COMPARE_SECTION_TREND}</h2>
            <div className="compare__filter">
              <span className="compare__filter-label">{TREND_METRIC_LABEL}</span>
              <div className="compare__segment" role="group" aria-label={TREND_METRIC_LABEL}>
                {TREND_METRICS.map((entry: TrendMetric): ReactElement => (
                  <button
                    key={entry.key}
                    type="button"
                    className="compare__segment-button"
                    aria-pressed={metric === entry.key}
                    onClick={(): void => {
                      setMetric(entry.key);
                    }}
                  >
                    {entry.label}
                  </button>
                ))}
              </div>
            </div>
            <CompareChart series={series} marks={marks} metric={metric} />
          </section>
          <section
            id={`${SECTION_ID_PREFIX}marks`}
            data-section="marks"
            className="consumption__section"
          >
            <h2 className="consumption__heading">{COMPARE_SECTION_MARKS}</h2>
            <CompareMarks marks={marks} metric={metric} onChanged={reload} />
          </section>
          <section
            id={`${SECTION_ID_PREFIX}skills`}
            data-section="skills"
            className="consumption__section"
          >
            <h2 className="consumption__heading">{COMPARE_SECTION_SKILLS}</h2>
            <CompareSkills skills={data.skills} />
          </section>
        </div>
      </div>
    );
  }

  function renderState(): ReactElement | null {
    if (backfill !== null) {
      const total: number = Math.max(backfill.total, 1);
      const percent: number = Math.min(100, (backfill.done / total) * 100);
      return (
        <div className="consumption__state compare__progress" role="status">
          <div className="compare__progress-body">
            <div className="consumption__state-title">
              {backfillText(backfill.done, backfill.total)}
            </div>
            <div className="consumption__stack">
              <span
                className="consumption__stack-part compare__progress-fill"
                style={{ width: `${percent.toFixed(1)}%` }}
              />
            </div>
          </div>
        </div>
      );
    }
    if (error !== null) {
      return (
        <div className="consumption__state consumption__state--error" role="alert">
          <div>
            <div className="consumption__state-title">{COMPARE_ERROR_TITLE}</div>
            <div className="consumption__state-text">{error}</div>
          </div>
          <button type="button" className="consumption__button" onClick={reload}>
            {COMPARE_RETRY_LABEL}
          </button>
        </div>
      );
    }
    if (view === null && isLoading) {
      return (
        <div className="consumption__state" role="status">
          <span className="consumption__spinner" aria-hidden="true" />
          <div className="consumption__state-title">{COMPARE_LOADING_TITLE}</div>
        </div>
      );
    }
    return null;
  }

  return (
    <div className="consumption" ref={scrollRef} onScroll={updateActive}>
      <header className="consumption__head compare__head">
        <h1 className="consumption__title">
          <ReceiptIcon size={14} />
          {COMPARE_TITLE}
        </h1>
        <span className="consumption__head-gap" />
        <button
          type="button"
          className="consumption__button"
          title={COMPARE_CLOSE_TITLE}
          onClick={onClose}
        >
          {COMPARE_CLOSE_LABEL}
        </button>
      </header>
      {renderState()}
      {view === null || backfill !== null ? null : renderBody(view)}
    </div>
  );
}
