import { useEffect, useRef, useState, type MouseEvent, type ReactElement } from 'react';
import type { MarkEffect } from '@/lib/bindings/MarkEffect';
import type { MetricSeries } from '@/lib/bindings/MetricSeries';
import type { WeekPoint } from '@/lib/bindings/WeekPoint';
import {
  TREND_ARIA,
  TREND_LEGEND_AUTO,
  TREND_LEGEND_BAND,
  TREND_LEGEND_HAND,
  TREND_LEGEND_MEDIAN,
  TREND_NO_DATA,
  markFlagTitle,
  trendTip,
} from './compareTexts';
import { formatTrendValue } from './formatConsumption';

const HEIGHT = 240;
const PAD_LEFT = 52;
const PAD_RIGHT = 12;
const PLOT_TOP = 30;
const PLOT_BOTTOM = 206;
const LABEL_Y = 226;
const FLAG_Y = 12;
const FALLBACK_WIDTH = 720;
const GRID_LINES = 4;
const DAY_MS = 86_400_000;
const WEEK_DAYS = 7;
const HALF_WEEK_MS = 3.5 * DAY_MS;
const LABEL_MIN_GAP = 64;
const FLAG_CHAR_WIDTH = 6;
const FLAG_PAD = 10;
const POINT_RADIUS = 3;
const KIND_HAND = 'hand';

export interface NumberedMark {
  number: number;
  mark: MarkEffect;
}

interface FlagGroup {
  date: string;
  marks: NumberedMark[];
}

function timeOf(date: string): number {
  return Date.parse(`${date}T00:00:00Z`);
}

function dayLabel(date: string): string {
  const parts: string[] = date.split('-');
  return `${parts[2] ?? ''}.${parts[1] ?? ''}.`;
}

function flagText(group: FlagGroup): string {
  const numbers: number[] = group.marks.map((entry: NumberedMark): number => entry.number);
  const first: number = Math.min(...numbers);
  const last: number = Math.max(...numbers);
  return first === last ? String(first) : `${String(first)}–${String(last)}`;
}

function groupByDay(marks: readonly NumberedMark[]): FlagGroup[] {
  const groups: FlagGroup[] = [];
  for (const entry of marks) {
    const existing: FlagGroup | undefined = groups.find(
      (group: FlagGroup): boolean => group.date === entry.mark.date,
    );
    if (existing === undefined) {
      groups.push({ date: entry.mark.date, marks: [entry] });
    } else {
      existing.marks.push(entry);
    }
  }
  return groups;
}

interface CompareChartProps {
  series: MetricSeries | undefined;
  marks: readonly NumberedMark[];
  metric: string;
}

export function CompareChart({ series, marks, metric }: CompareChartProps): ReactElement {
  const frameRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState<number>(FALLBACK_WIDTH);
  const [hover, setHover] = useState<number | null>(null);

  useEffect((): (() => void) | undefined => {
    const frame: HTMLDivElement | null = frameRef.current;
    if (frame === null) {
      return undefined;
    }
    const observer: ResizeObserver = new ResizeObserver((entries: ResizeObserverEntry[]): void => {
      const entry: ResizeObserverEntry | undefined = entries[0];
      if (entry !== undefined && entry.contentRect.width > 0) {
        setWidth(entry.contentRect.width);
      }
    });
    observer.observe(frame);
    return (): void => {
      observer.disconnect();
    };
  }, []);

  const points: WeekPoint[] = series?.points ?? [];
  if (points.length === 0) {
    return <p className="consumption__note">{TREND_NO_DATA}</p>;
  }

  const first: WeekPoint = points[0] as WeekPoint;
  const last: WeekPoint = points[points.length - 1] as WeekPoint;
  const tMin: number = timeOf(first.weekStart);
  const tMax: number = timeOf(last.weekStart) + WEEK_DAYS * DAY_MS;
  const plotWidth: number = Math.max(1, width - PAD_LEFT - PAD_RIGHT);
  const yMax: number = Math.max(
    ...points.map((point: WeekPoint): number => Math.max(point.p75, point.median)),
    Number.MIN_VALUE,
  );
  const plotHeight: number = PLOT_BOTTOM - PLOT_TOP;

  const xAt = (time: number): number => PAD_LEFT + ((time - tMin) / (tMax - tMin)) * plotWidth;
  const xOfWeek = (point: WeekPoint): number => xAt(timeOf(point.weekStart) + HALF_WEEK_MS);
  const yAt = (value: number): number => PLOT_BOTTOM - (value / yMax) * plotHeight;

  const line: string = points
    .map(
      (point: WeekPoint): string => `${xOfWeek(point).toFixed(1)},${yAt(point.median).toFixed(1)}`,
    )
    .join(' ');
  const band: string = [
    ...points.map(
      (point: WeekPoint): string => `${xOfWeek(point).toFixed(1)},${yAt(point.p75).toFixed(1)}`,
    ),
    ...[...points]
      .reverse()
      .map(
        (point: WeekPoint): string => `${xOfWeek(point).toFixed(1)},${yAt(point.p25).toFixed(1)}`,
      ),
  ].join(' ');

  const gridValues: number[] = [];
  for (let step: number = 1; step <= GRID_LINES; step += 1) {
    gridValues.push((yMax / GRID_LINES) * step);
  }

  const labelEvery: number = Math.max(1, Math.ceil(LABEL_MIN_GAP / (plotWidth / points.length)));
  const visibleGroups: FlagGroup[] = groupByDay(marks).filter((group: FlagGroup): boolean => {
    const time: number = timeOf(group.date);
    return time >= tMin && time <= tMax;
  });

  const onMove = (event: MouseEvent<SVGSVGElement>): void => {
    const box: DOMRect = event.currentTarget.getBoundingClientRect();
    const x: number = event.clientX - box.left;
    let nearest: number = 0;
    let best: number = Number.POSITIVE_INFINITY;
    points.forEach((point: WeekPoint, position: number): void => {
      const distance: number = Math.abs(xOfWeek(point) - x);
      if (distance < best) {
        best = distance;
        nearest = position;
      }
    });
    setHover(nearest);
  };

  const hovered: WeekPoint | undefined = hover === null ? undefined : points[hover];

  return (
    <div className="consumption__curve">
      <div className="consumption__curve-frame" ref={frameRef}>
        <svg
          width={width}
          height={HEIGHT}
          viewBox={`0 0 ${String(width)} ${String(HEIGHT)}`}
          role="img"
          aria-label={TREND_ARIA}
          onMouseMove={onMove}
          onMouseLeave={(): void => {
            setHover(null);
          }}
        >
          {gridValues.map((value: number): ReactElement => (
            <g key={value}>
              <line
                className="consumption__curve-grid"
                x1={PAD_LEFT}
                x2={width - PAD_RIGHT}
                y1={yAt(value)}
                y2={yAt(value)}
              />
              <text
                className="consumption__curve-axis"
                x={PAD_LEFT - 6}
                y={yAt(value) + 3}
                textAnchor="end"
              >
                {formatTrendValue(metric, value)}
              </text>
            </g>
          ))}
          <line
            className="consumption__curve-grid"
            x1={PAD_LEFT}
            x2={width - PAD_RIGHT}
            y1={PLOT_BOTTOM}
            y2={PLOT_BOTTOM}
          />
          {points.length > 1 ? <polygon className="compare__band" points={band} /> : null}
          <polyline className="consumption__curve-line" points={line} />
          {points.map((point: WeekPoint, position: number): ReactElement => (
            <g key={point.weekStart}>
              <circle
                className="compare__point"
                cx={xOfWeek(point)}
                cy={yAt(point.median)}
                r={POINT_RADIUS}
              />
              {position % labelEvery === 0 ? (
                <text
                  className="consumption__curve-axis"
                  x={xOfWeek(point)}
                  y={LABEL_Y}
                  textAnchor="middle"
                >
                  {dayLabel(point.weekStart)}
                </text>
              ) : null}
            </g>
          ))}
          {visibleGroups.map((group: FlagGroup): ReactElement => {
            const x: number = xAt(timeOf(group.date));
            const isHand: boolean = group.marks.some(
              (entry: NumberedMark): boolean => entry.mark.kind === KIND_HAND,
            );
            const text: string = flagText(group);
            const flagWidth: number = text.length * FLAG_CHAR_WIDTH + FLAG_PAD;
            return (
              <g key={group.date}>
                <title>
                  {markFlagTitle(
                    dayLabel(group.date),
                    group.marks.map(
                      (entry: NumberedMark): string =>
                        `${String(entry.number)} ${entry.mark.label}`,
                    ),
                  )}
                </title>
                <line
                  className={
                    isHand
                      ? 'compare__mark-line compare__mark-line--hand'
                      : 'compare__mark-line compare__mark-line--auto'
                  }
                  x1={x}
                  x2={x}
                  y1={FLAG_Y + 8}
                  y2={PLOT_BOTTOM}
                />
                <rect
                  className="compare__flag"
                  x={x - flagWidth / 2}
                  y={FLAG_Y - 8}
                  width={flagWidth}
                  height={16}
                  rx={3}
                />
                <text className="compare__flag-text" x={x} y={FLAG_Y + 3} textAnchor="middle">
                  {text}
                </text>
              </g>
            );
          })}
          {hovered === undefined ? null : (
            <line
              className="consumption__curve-hover"
              x1={xOfWeek(hovered)}
              x2={xOfWeek(hovered)}
              y1={PLOT_TOP}
              y2={PLOT_BOTTOM}
            />
          )}
        </svg>
        {hovered === undefined ? null : (
          <div
            className="consumption__curve-tip compare__tip"
            style={{
              left: Math.min(Math.max(0, xOfWeek(hovered) - 120), Math.max(0, width - 340)),
            }}
          >
            {trendTip(
              dayLabel(hovered.weekStart),
              formatTrendValue(metric, hovered.median),
              `${formatTrendValue(metric, hovered.p25)}–${formatTrendValue(metric, hovered.p75)}`,
              hovered.n,
            )}
          </div>
        )}
      </div>
      <ul className="consumption__legend">
        <li className="consumption__legend-item">
          <span className="consumption__dot consumption__dot--context" />
          {TREND_LEGEND_MEDIAN}
        </li>
        <li className="consumption__legend-item">
          <span className="consumption__dot compare__dot--band" />
          {TREND_LEGEND_BAND}
        </li>
        <li className="consumption__legend-item">
          <span className="compare__legend-line compare__legend-line--auto" />
          {TREND_LEGEND_AUTO}
        </li>
        <li className="consumption__legend-item">
          <span className="compare__legend-line compare__legend-line--hand" />
          {TREND_LEGEND_HAND}
        </li>
      </ul>
    </div>
  );
}
