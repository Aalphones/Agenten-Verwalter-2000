import { Fragment, type ReactElement } from 'react';
import type { StationConsumption } from '@/lib/bindings/StationConsumption';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  formatCount,
  formatModelName,
  formatShare,
  formatTokens,
  formatUsd,
} from './formatConsumption';

const COLUMN_MODEL = 'Modell';
const COLUMN_CALLS = 'Aufrufe';
const COLUMN_COST = 'Kosten';
const COLUMN_SHARE = 'Anteil';
const COLUMN_DELTA = 'ggü. Stufe';
const COLUMN_START = 'Start';
const COLUMN_PEAK = 'Spitze';
const COLUMN_THEME = 'größter Posten';
const NO_COMPARISON = '–';

interface PhaseGroup {
  key: string;
  title: string;
  stations: StationConsumption[];
  usd: number;
}

interface StationConsumptionTableProps {
  stations: readonly StationConsumption[];
  totalUsd: number;
  onOpenStation: (sessionId: string) => void;
}

interface StationRowProps {
  station: StationConsumption;
  totalUsd: number;
  hasFlags: boolean;
  onOpenStation: (sessionId: string) => void;
}

function phaseTitle(key: string, title: string): string {
  if (/^\d+$/.test(key)) {
    return `Phase ${key} · ${title}`;
  }
  if (key === title) {
    return title;
  }
  return `${key} · ${title}`;
}

function stateText(state: string): string {
  switch (state) {
    case 'not_started':
      return 'noch nicht gestartet';
    case 'not_claude':
      return 'andere Betriebsart';
    case 'no_transcript':
    default:
      return 'kein Verlauf';
  }
}

function comparisonText(value: number): string {
  const percent: number = Math.round(value * 100);
  if (percent > 0) {
    return `+${formatCount(percent)} %`;
  }
  return `${formatCount(percent)} %`;
}

function phaseGroups(stations: readonly StationConsumption[]): PhaseGroup[] {
  const groups: PhaseGroup[] = [];
  for (const station of stations) {
    let group: PhaseGroup | undefined = groups.find(
      (candidate: PhaseGroup): boolean => candidate.key === station.phaseKey,
    );
    if (group === undefined) {
      group = {
        key: station.phaseKey,
        title: station.phaseTitle,
        stations: [],
        usd: 0,
      };
      groups.push(group);
    }
    group.stations.push(station);
    group.usd += station.usd;
  }
  return groups;
}

function StationRow({ station, totalUsd, hasFlags, onOpenStation }: StationRowProps): ReactElement {
  const sessionId: string | null = station.sessionId;
  const canOpen: boolean = station.state === 'done' && sessionId !== null;
  const modelClassName: string =
    station.model?.startsWith('opus') === true
      ? 'implementation-consumption__model implementation-consumption__model--opus'
      : 'implementation-consumption__model';
  const deltaTitle: string | undefined =
    station.vsStageMedianUsd === null || station.vsStageN === null
      ? undefined
      : `Median ${formatUsd(station.vsStageMedianUsd)} · n ${formatCount(station.vsStageN)}`;

  return (
    <tr
      className={
        canOpen ? 'consumption__row implementation-consumption__row--clickable' : 'consumption__row'
      }
    >
      <td className="consumption__name" data-label="Station">
        {canOpen && sessionId !== null ? (
          <button
            type="button"
            className="implementation-consumption__station-link"
            title="Beleg der Station öffnen"
            onClick={(): void => {
              onOpenStation(sessionId);
            }}
          >
            {station.stage}
            {station.sessionNumber !== null && (
              <span className="implementation-consumption__muted">
                {' '}
                · #{formatCount(station.sessionNumber)}
              </span>
            )}
          </button>
        ) : (
          <>
            <span>{station.stage}</span>
            {station.sessionNumber !== null && (
              <span className="implementation-consumption__muted">
                {' '}
                · #{formatCount(station.sessionNumber)}
              </span>
            )}
            <span className="implementation-consumption__row-state">
              {stateText(station.state)}
            </span>
          </>
        )}
      </td>
      <td className="implementation-consumption__optional" data-label={COLUMN_MODEL}>
        {canOpen && station.model !== null ? (
          <span className={modelClassName}>{formatModelName(station.model)}</span>
        ) : null}
      </td>
      <td
        className="consumption__num implementation-consumption__optional"
        data-label={COLUMN_CALLS}
      >
        {canOpen ? formatCount(station.calls) : null}
      </td>
      <td className="consumption__num" data-label={COLUMN_COST}>
        {canOpen ? formatUsd(station.usd) : null}
      </td>
      <td
        className="consumption__num implementation-consumption__optional"
        data-label={COLUMN_SHARE}
      >
        {canOpen ? <ConsumptionShare share={shareOf(station.usd, totalUsd)} /> : null}
      </td>
      <td
        className={`consumption__num implementation-consumption__optional${station.vsStageHigh ? ' implementation-consumption__delta--high' : ''}`}
        data-label={COLUMN_DELTA}
        title={deltaTitle}
      >
        {canOpen
          ? station.vsStage === null
            ? NO_COMPARISON
            : comparisonText(station.vsStage)
          : null}
      </td>
      <td className="consumption__num consumption__hide-md" data-label={COLUMN_START}>
        {canOpen ? formatTokens(station.startContext) : null}
      </td>
      <td className="consumption__num" data-label={COLUMN_PEAK}>
        {canOpen ? formatTokens(station.peakContext) : null}
      </td>
      <td className="implementation-consumption__optional" data-label={COLUMN_THEME}>
        {canOpen && station.topTheme !== null ? (
          <>
            {station.topTheme} {formatShare(station.topThemeShare)}
          </>
        ) : null}
      </td>
      {hasFlags && (
        <td className="implementation-consumption__optional" data-label="Hinweise">
          {canOpen && station.compactions > 0 && (
            <span className="implementation-consumption__flag implementation-consumption__flag--waiting">
              zusammengefasst
            </span>
          )}
          {canOpen && station.rewrites > 0 && (
            <span className="implementation-consumption__flag implementation-consumption__flag--cold">
              Cache neu ×{formatCount(station.rewrites)}
            </span>
          )}
        </td>
      )}
    </tr>
  );
}

export function StationConsumptionTable({
  stations,
  totalUsd,
  onOpenStation,
}: StationConsumptionTableProps): ReactElement {
  const groups: PhaseGroup[] = phaseGroups(stations);
  const hasFlags: boolean = stations.some(
    (station: StationConsumption): boolean => station.compactions > 0 || station.rewrites > 0,
  );
  const columnCount: number = hasFlags ? 10 : 9;

  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table implementation-consumption__table">
        <thead>
          <tr>
            <th scope="col">Station</th>
            <th scope="col" className="implementation-consumption__optional">
              {COLUMN_MODEL}
            </th>
            <th scope="col" className="consumption__num implementation-consumption__optional">
              {COLUMN_CALLS}
            </th>
            <th scope="col" className="consumption__num">
              {COLUMN_COST}
            </th>
            <th scope="col" className="consumption__num implementation-consumption__optional">
              {COLUMN_SHARE}
            </th>
            <th
              scope="col"
              className="consumption__num implementation-consumption__optional"
              title="Kosten im Vergleich zum Median gleicher Stufe und gleichen Modells der 30 Tage davor"
            >
              {COLUMN_DELTA}
            </th>
            <th scope="col" className="consumption__num consumption__hide-md">
              {COLUMN_START}
            </th>
            <th scope="col" className="consumption__num">
              {COLUMN_PEAK}
            </th>
            <th scope="col" className="implementation-consumption__optional">
              {COLUMN_THEME}
            </th>
            {hasFlags && (
              <th scope="col" className="implementation-consumption__optional">
                Hinweise
              </th>
            )}
          </tr>
        </thead>
        <tbody>
          {groups.map((group: PhaseGroup): ReactElement => (
            <Fragment key={group.key}>
              <tr className="implementation-consumption__phase">
                <th scope="rowgroup" colSpan={columnCount}>
                  <span>{phaseTitle(group.key, group.title)}</span>
                  <span className="implementation-consumption__phase-total">
                    {formatUsd(group.usd)}
                    <ConsumptionShare share={shareOf(group.usd, totalUsd)} emphasized />
                  </span>
                </th>
              </tr>
              {group.stations.map((station: StationConsumption): ReactElement => (
                <StationRow
                  key={station.stationId}
                  station={station}
                  totalUsd={totalUsd}
                  hasFlags={hasFlags}
                  onOpenStation={onOpenStation}
                />
              ))}
            </Fragment>
          ))}
          {groups.length === 0 && (
            <tr>
              <td className="consumption__muted" colSpan={columnCount}>
                Noch keine Stationen vorhanden.
              </td>
            </tr>
          )}
        </tbody>
      </table>
    </div>
  );
}
