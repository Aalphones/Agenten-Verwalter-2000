import type { ReactElement } from 'react';
import type { ImplementationConsumption as ImplementationConsumptionData } from '@/lib/bindings/ImplementationConsumption';
import type { StationConsumption } from '@/lib/bindings/StationConsumption';
import type { StageSum } from '@/lib/bindings/StageSum';
import { CloudConsumption, type CloudStationLabel } from './CloudConsumption';
import { ConsumptionOwnRuns } from './ConsumptionOwnRuns';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import { ConsumptionThemes } from './ConsumptionThemes';
import { CLOSE_LABEL, RECALCULATE_LABEL, THEMES_HEADING } from './consumptionTexts';
import {
  formatClock,
  formatCount,
  formatShare,
  formatTokens,
  formatUsd,
} from './formatConsumption';
import { StationConsumptionTable } from './StationConsumptionTable';
import { useImplementationConsumption } from './useImplementationConsumption';
import './ConsumptionView.css';
import './ImplementationConsumption.css';

const TITLE = 'Verbrauch der Umsetzung';
const STAND_PREFIX = 'Stand';
const LOADING_TEXT = 'Verbrauch der Stationen wird berechnet …';
const ERROR_TITLE = 'Verbrauch nicht berechenbar';
const EMPTY_THEMES = 'Noch keine Stationsverläufe mit Verbrauch vorhanden.';
const STATIONS_LABEL = 'Stationen';
const CALLS_LABEL = 'Aufrufe';
const OPUS_LABEL = 'Opus-Anteil';
const HIGHEST_COST_LABEL = 'teuerste Station';
const PEAK_LABEL = 'höchste Spitze';
const BASE_LABEL = 'Grundlast';
const STAGES_HEADING = 'Je Stufe';
const RUNS_HEADING = 'Läufe des Verwalters für diese Umsetzung';
const STAGE_HEADER = 'Stufe';
const STATION_COUNT_HEADER = 'Stationen';
const CALL_COUNT_HEADER = 'Aufrufe';
const PER_STATION_HEADER = 'je Station';
const COST_HEADER = 'Kosten';
const SHARE_HEADER = 'Anteil';

interface ImplementationConsumptionProps {
  implementationId: string;
  onClose: () => void;
  onOpenStation: (sessionId: string) => void;
}

interface Kpi {
  value: string;
  label: string;
  extra?: string;
}

interface KpiCardProps {
  kpi: Kpi;
}

interface StageTableProps {
  stages: readonly StageSum[];
  totalUsd: number;
}

function topStation(stations: readonly StationConsumption[]): StationConsumption | null {
  let result: StationConsumption | null = null;
  for (const station of stations) {
    if (station.state !== 'done') {
      continue;
    }
    if (result === null || station.usd > result.usd) {
      result = station;
    }
  }
  return result;
}

function peakContext(stations: readonly StationConsumption[]): number {
  let result: number = 0;
  for (const station of stations) {
    if (station.state === 'done' && station.peakContext > result) {
      result = station.peakContext;
    }
  }
  return result;
}

function overviewKpis(data: ImplementationConsumptionData): Kpi[] {
  const expensive: StationConsumption | null = topStation(data.stations);
  const baseTheme = data.themes.find((theme) => theme.name === 'Grundlast');
  const expensiveExtra: string =
    expensive === null
      ? '—'
      : `${expensive.stage} · ${formatShare(shareOf(expensive.usd, data.usd))}`;
  const expensiveNumber: string =
    expensive?.sessionNumber === null || expensive?.sessionNumber === undefined
      ? '—'
      : `#${formatCount(expensive.sessionNumber)}`;

  return [
    {
      value: formatUsd(data.usd),
      label: 'API-Gegenwert',
      extra: `${formatCount(data.stations.length)} ${STATIONS_LABEL}`,
    },
    { value: formatCount(data.calls), label: CALLS_LABEL },
    {
      value: formatShare(data.opusShare),
      label: OPUS_LABEL,
      extra: `Sonnet ${formatShare(1 - data.opusShare)}`,
    },
    { value: expensiveNumber, label: HIGHEST_COST_LABEL, extra: expensiveExtra },
    { value: formatTokens(peakContext(data.stations)), label: PEAK_LABEL },
    {
      value: formatShare(shareOf(baseTheme?.usd ?? 0, data.usd)),
      label: BASE_LABEL,
      extra: 'in jeder Station Posten 1',
    },
  ];
}

function cloudStationLabels(stations: readonly StationConsumption[]): CloudStationLabel[] {
  return stations.map((station: StationConsumption): CloudStationLabel => ({
    stationId: station.stationId,
    label: `${station.stage} · ${station.phaseTitle}`,
    sessionId: station.sessionId,
  }));
}

function KpiCard({ kpi }: KpiCardProps): ReactElement {
  return (
    <div className="implementation-consumption__kpi">
      <div className="implementation-consumption__kpi-value">{kpi.value}</div>
      <div className="implementation-consumption__kpi-label">{kpi.label}</div>
      {kpi.extra !== undefined && (
        <div className="implementation-consumption__kpi-extra">{kpi.extra}</div>
      )}
    </div>
  );
}

function StageTable({ stages, totalUsd }: StageTableProps): ReactElement {
  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table">
        <thead>
          <tr>
            <th scope="col">{STAGE_HEADER}</th>
            <th scope="col" className="consumption__num">
              {STATION_COUNT_HEADER}
            </th>
            <th scope="col" className="consumption__num">
              {CALL_COUNT_HEADER}
            </th>
            <th scope="col" className="consumption__num">
              {PER_STATION_HEADER}
            </th>
            <th scope="col" className="consumption__num">
              {COST_HEADER}
            </th>
            <th scope="col" className="consumption__num">
              {SHARE_HEADER}
            </th>
          </tr>
        </thead>
        <tbody>
          {stages.map((stage: StageSum): ReactElement => (
            <tr key={stage.stage} className="consumption__row">
              <th scope="row" className="consumption__name">
                {stage.stage}
              </th>
              <td className="consumption__num" data-label={STATION_COUNT_HEADER}>
                {formatCount(stage.stations)}
              </td>
              <td className="consumption__num" data-label={CALL_COUNT_HEADER}>
                {formatCount(stage.calls)}
              </td>
              <td className="consumption__num" data-label={PER_STATION_HEADER}>
                {formatUsd(stage.stations > 0 ? stage.usd / stage.stations : 0)}
              </td>
              <td className="consumption__num" data-label={COST_HEADER}>
                {formatUsd(stage.usd)}
              </td>
              <td className="consumption__num" data-label={SHARE_HEADER}>
                <ConsumptionShare share={shareOf(stage.usd, totalUsd)} />
              </td>
            </tr>
          ))}
          {stages.length === 0 && (
            <tr>
              <td className="consumption__muted" colSpan={6}>
                Noch keine Stationen mit Verlauf.
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}

function renderState(
  isLoading: boolean,
  error: string | null,
  recalculate: () => void,
): ReactElement | null {
  if (isLoading) {
    return (
      <p className="implementation-consumption__state" role="status">
        {LOADING_TEXT}
      </p>
    );
  }
  if (error !== null) {
    return (
      <div
        className="implementation-consumption__state implementation-consumption__state--error"
        role="alert"
      >
        <div>
          <strong>{ERROR_TITLE}</strong>
          <p>{error}</p>
        </div>
        <button type="button" className="consumption__button" onClick={recalculate}>
          {RECALCULATE_LABEL}
        </button>
      </div>
    );
  }
  return null;
}

export function ImplementationConsumption({
  implementationId,
  onClose,
  onOpenStation,
}: ImplementationConsumptionProps): ReactElement {
  const { data, error, fetchedAt, isLoading, recalculate } =
    useImplementationConsumption(implementationId);
  const kpis: Kpi[] = data === null ? [] : overviewKpis(data);
  const state: ReactElement | null = renderState(isLoading, error, recalculate);

  return (
    <div className="implementation-consumption" aria-busy={isLoading}>
      <header className="implementation-consumption__header">
        <div>
          <h2>{TITLE}</h2>
          <p>
            {fetchedAt === null
              ? `${STAND_PREFIX}: wird berechnet`
              : `${STAND_PREFIX} ${formatClock(fetchedAt)} · aus den Stationsverläufen`}
          </p>
        </div>
        <div className="implementation-consumption__actions">
          <button
            type="button"
            className="consumption__button"
            onClick={recalculate}
            disabled={isLoading}
          >
            {RECALCULATE_LABEL}
          </button>
          <button type="button" className="consumption__button" onClick={onClose}>
            {CLOSE_LABEL}
          </button>
        </div>
      </header>
      {state}
      {data !== null && !isLoading && (
        <div className="implementation-consumption__content">
          <section aria-labelledby="implementation-consumption-overview">
            <h3
              className="implementation-consumption__sr-only"
              id="implementation-consumption-overview"
            >
              Überblick
            </h3>
            <div className="implementation-consumption__kpis">
              {kpis.map((kpi: Kpi, index: number): ReactElement => (
                <KpiCard key={`${kpi.label}-${String(index)}`} kpi={kpi} />
              ))}
            </div>
          </section>
          <section
            className="implementation-consumption__section"
            aria-labelledby="implementation-consumption-stations"
          >
            <h3 id="implementation-consumption-stations">Stationen</h3>
            <StationConsumptionTable
              stations={data.stations}
              totalUsd={data.usd}
              onOpenStation={onOpenStation}
            />
            <p className="consumption__note">Klick auf eine Station öffnet ihren Beleg.</p>
          </section>
          <CloudConsumption
            scope={{ kind: 'implementation', implementationId }}
            stations={cloudStationLabels(data.stations)}
            onOpenStation={onOpenStation}
          />
          <section
            className="implementation-consumption__section"
            aria-labelledby="implementation-consumption-themes"
          >
            <h3 id="implementation-consumption-themes">{THEMES_HEADING} · alle Stationen</h3>
            {data.themes.length > 0 ? (
              <ConsumptionThemes themes={data.themes} total={data.usd} />
            ) : (
              <p className="consumption__note">{EMPTY_THEMES}</p>
            )}
          </section>
          <section
            className="implementation-consumption__section"
            aria-labelledby="implementation-consumption-stages"
          >
            <h3 id="implementation-consumption-stages">{STAGES_HEADING}</h3>
            <StageTable stages={data.stages} totalUsd={data.usd} />
          </section>
          <section
            className="implementation-consumption__section"
            aria-labelledby="implementation-consumption-own-runs"
          >
            <h3 id="implementation-consumption-own-runs">{RUNS_HEADING}</h3>
            <ConsumptionOwnRuns ownRuns={data.ownRuns} totalUsd={data.usd} />
          </section>
        </div>
      )}
    </div>
  );
}
