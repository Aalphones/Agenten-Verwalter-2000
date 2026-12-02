import type { CSSProperties, ReactElement, ReactNode } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatClock } from '@/features/context/formatTokens';
import type { ProjectGroup } from '@/features/sessions-overview/overviewModel';
import {
  FORECAST_TITLES,
  OTHER_DEVICES,
  formatPercent,
  formatTempo,
} from '@/features/sessions-overview/overviewTexts';
import type { QuotaForecast } from '@/lib/bindings/QuotaForecast';

const FULL = 100;
const MS_PER_MINUTE = 60_000;

interface QuotaForecastBarProps {
  forecast: QuotaForecast;
  groups: readonly ProjectGroup[];
  foreignShare: number | null;
  hotKey: string | null;
  onToggle: (projectId: string) => void;
}

interface Segment {
  key: string;
  label: string;
  share: number;
  color: string;
  isInteractive: boolean;
}

/** Prognose bis zum Reset: Balken bis 100 % mit Abschnitten je Vorhaben, schraffierter
 *  Hochrechnung und einem Strich am Limit; darunter Legende und ein Satz. */
export function QuotaForecastBar({
  forecast,
  groups,
  foreignShare,
  hotKey,
  onToggle,
}: QuotaForecastBarProps): ReactElement {
  const segments: Segment[] = [
    ...groups
      .filter((group: ProjectGroup) => (group.share ?? 0) > 0)
      .sort((first: ProjectGroup, second: ProjectGroup) => (second.share ?? 0) - (first.share ?? 0))
      .map((group: ProjectGroup): Segment => ({
        key: group.projectId,
        label: group.name,
        share: group.share ?? 0,
        color: group.color,
        isInteractive: true,
      })),
    ...(foreignShare !== null && foreignShare > 0
      ? [
          {
            key: 'foreign',
            label: OTHER_DEVICES,
            share: foreignShare,
            color: 'var(--color-group-other)',
            isInteractive: false,
          },
        ]
      : []),
  ];
  const projected: number | null =
    forecast.tempo === null || forecast.atReset === null
      ? null
      : Math.max(Math.min(forecast.atReset, FULL) - forecast.percent, 0);
  const isDimmed: boolean = hotKey !== null;

  return (
    <section className={`quota-forecast severity severity--${forecast.kind}`} aria-label="Prognose">
      <header className="quota-forecast__head">
        <span className="quota-forecast__title">
          <SeverityIcon severity={forecast.kind} size={13} />
          {FORECAST_TITLES[forecast.kind]}
        </span>
        {forecast.tempo !== null && (
          <span className="quota-forecast__tempo">{`Tempo ${formatTempo(forecast.tempo)}`}</span>
        )}
      </header>
      <div className={`quota-forecast__bar${isDimmed ? ' is-dim' : ''}`}>
        {segments.map((segment: Segment) => (
          <SegmentView
            key={segment.key}
            segment={segment}
            isHot={hotKey === segment.key}
            onToggle={onToggle}
          />
        ))}
        {projected !== null && projected > 0 && (
          <span className="quota-forecast__projection" style={{ width: `${String(projected)}%` }} />
        )}
        <span className="quota-forecast__limit" />
      </div>
      <div className="quota-forecast__scale">
        <span>{`jetzt ${formatPercent(forecast.percent)}`}</span>
        <span>Limit</span>
      </div>
      <ul className="quota-forecast__legend">
        {segments.map((segment: Segment) => (
          <li key={segment.key}>
            <LegendItem segment={segment} isHot={hotKey === segment.key} onToggle={onToggle} />
          </li>
        ))}
      </ul>
      <ForecastSentence forecast={forecast} />
    </section>
  );
}

interface ItemProps {
  segment: Segment;
  isHot: boolean;
  onToggle: (projectId: string) => void;
}

function colorStyle(segment: Segment): CSSProperties {
  return { '--segment-color': segment.color } as CSSProperties;
}

function SegmentView({ segment, isHot, onToggle }: ItemProps): ReactElement {
  const className = `quota-forecast__seg${isHot ? ' is-hot' : ''}${segment.key === 'foreign' ? ' quota-forecast__seg--foreign' : ''}`;
  const style: CSSProperties = { ...colorStyle(segment), width: `${String(segment.share)}%` };
  const title = `${segment.label}: ${formatPercent(segment.share)}`;
  if (!segment.isInteractive) {
    return <span className={className} style={style} title={title} />;
  }
  return (
    <button
      type="button"
      className={className}
      style={style}
      title={title}
      aria-label={title}
      aria-pressed={isHot}
      onClick={(): void => {
        onToggle(segment.key);
      }}
    />
  );
}

function LegendItem({ segment, isHot, onToggle }: ItemProps): ReactElement {
  const content: ReactNode = (
    <>
      <span className="quota-forecast__swatch" style={colorStyle(segment)} />
      {segment.label}
      <b>{formatPercent(segment.share)}</b>
    </>
  );
  if (!segment.isInteractive) {
    return <span className="quota-forecast__legend-item">{content}</span>;
  }
  return (
    <button
      type="button"
      className={`quota-forecast__legend-item${isHot ? ' is-hot' : ''}`}
      aria-pressed={isHot}
      onClick={(): void => {
        onToggle(segment.key);
      }}
    >
      {content}
    </button>
  );
}

function ForecastSentence({ forecast }: { forecast: QuotaForecast }): ReactElement | null {
  if (forecast.tempo === null || forecast.resetsAt === null) {
    return null;
  }
  const resetClock: string = formatClock(forecast.resetsAt);
  if (forecast.kind === 'critical' && forecast.hitsLimitAt !== null) {
    const minutes: number = Math.max(
      0,
      Math.round((forecast.resetsAt - forecast.hitsLimitAt) / MS_PER_MINUTE),
    );
    return (
      <p className="quota-forecast__text">
        {'Bei diesem Tempo ist das Limit um '}
        <b>{formatClock(forecast.hitsLimitAt)}</b>
        {' erreicht, '}
        <b>{`${String(minutes)} Min`}</b>
        {' vor dem Reset.'}
      </p>
    );
  }
  if (forecast.atReset === null) {
    return null;
  }
  return (
    <p className="quota-forecast__text">
      {`Bei diesem Tempo stehen am Reset um ${resetClock} etwa `}
      <b>{formatPercent(Math.min(forecast.atReset, FULL))}</b>
      {' auf der Uhr.'}
    </p>
  );
}
