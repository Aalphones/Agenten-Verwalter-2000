import { useEffect, useRef, useState, type MouseEvent, type ReactElement } from 'react';
import type { CallPoint } from '@/lib/bindings/CallPoint';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { ReceiptBlock } from '@/lib/bindings/ReceiptBlock';
import {
  CURVE_ARIA,
  CURVE_COMPACTION_MARK,
  CURVE_LEGEND_CONTEXT,
  CURVE_LEGEND_COST,
  CURVE_LEGEND_MARKS,
  CURVE_LEGEND_PINS,
  PIN_COUNT,
  THEME_BASE_NAME,
  curveTip,
  pinTitle,
  rewriteMarkText,
} from './consumptionTexts';
import { formatModelName, formatTokens, formatUsd } from './formatConsumption';

const HEIGHT = 260;
const PAD_LEFT = 44;
const PAD_RIGHT = 8;
const PLOT_TOP = 10;
const PLOT_BOTTOM = 180;
const BARS_BASELINE = 236;
const BARS_MAX_HEIGHT = 40;
const LABEL_Y = 254;
const STEP_SMALL = 50_000;
const STEP_MEDIUM = 100_000;
const STEP_LARGE = 200_000;
const SMALL_LIMIT = 250_000;
const MEDIUM_LIMIT = 600_000;
const LABEL_EVERY_SHORT = 10;
const LABEL_EVERY_MEDIUM = 20;
const LABEL_EVERY_LONG = 50;
const SHORT_LIMIT = 60;
const MEDIUM_LIMIT_CALLS = 150;
const FALLBACK_WIDTH = 720;
const PIN_RADIUS = 7;
const MARK_TEXT_GAP = 4;
const MARK_TEXT_Y = 22;
const BAR_FILL_RATIO = 0.7;

function axisStep(maxContext: number): number {
  if (maxContext <= SMALL_LIMIT) {
    return STEP_SMALL;
  }
  if (maxContext <= MEDIUM_LIMIT) {
    return STEP_MEDIUM;
  }
  return STEP_LARGE;
}

function labelEvery(count: number): number {
  if (count <= SHORT_LIMIT) {
    return LABEL_EVERY_SHORT;
  }
  if (count <= MEDIUM_LIMIT_CALLS) {
    return LABEL_EVERY_MEDIUM;
  }
  return LABEL_EVERY_LONG;
}

interface ConsumptionCurveProps {
  receipt: ConsumptionReceipt;
}

export function ConsumptionCurve({ receipt }: ConsumptionCurveProps): ReactElement {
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

  const points: CallPoint[] = receipt.curve;
  const count: number = points.length;
  const plotWidth: number = Math.max(1, width - PAD_LEFT - PAD_RIGHT);
  const maxContext: number = points.reduce(
    (max: number, point: CallPoint): number => Math.max(max, point.context),
    1,
  );
  const maxCost: number = points.reduce(
    (max: number, point: CallPoint): number => Math.max(max, point.usd),
    0,
  );
  const step: number = axisStep(maxContext);
  const yMax: number = Math.ceil(maxContext / step) * step;
  const plotHeight: number = PLOT_BOTTOM - PLOT_TOP;

  const xAt = (position: number): number => {
    if (count <= 1) {
      return PAD_LEFT;
    }
    return PAD_LEFT + (position / (count - 1)) * plotWidth;
  };
  const yAt = (context: number): number => PLOT_BOTTOM - (context / yMax) * plotHeight;
  const positionOfCall = (atCall: number): number => {
    const found: number = points.findIndex((point: CallPoint): boolean => point.index >= atCall);
    if (found < 0) {
      return Math.max(0, count - 1);
    }
    return found;
  };

  const linePoints: string = points
    .map(
      (point: CallPoint, position: number): string =>
        `${xAt(position).toFixed(1)},${yAt(point.context).toFixed(1)}`,
    )
    .join(' ');
  const areaPoints: string = `${xAt(0).toFixed(1)},${String(PLOT_BOTTOM)} ${linePoints} ${xAt(Math.max(0, count - 1)).toFixed(1)},${String(PLOT_BOTTOM)}`;

  const gridValues: number[] = [];
  for (let value: number = step; value <= yMax; value += step) {
    gridValues.push(value);
  }
  const every: number = labelEvery(count);
  const barWidth: number = Math.max(1, (plotWidth / Math.max(1, count)) * BAR_FILL_RATIO);

  const pins: ReceiptBlock[] = receipt.top
    .filter((block: ReceiptBlock): boolean => block.theme !== THEME_BASE_NAME)
    .slice(0, PIN_COUNT);

  const onMove = (event: MouseEvent<SVGSVGElement>): void => {
    if (count === 0) {
      return;
    }
    const box: DOMRect = event.currentTarget.getBoundingClientRect();
    const ratio: number = (event.clientX - box.left - PAD_LEFT) / plotWidth;
    const position: number = Math.round(Math.min(1, Math.max(0, ratio)) * (count - 1));
    setHover(position);
  };

  const hovered: CallPoint | undefined = hover === null ? undefined : points[hover];

  return (
    <div className="consumption__curve">
      <div className="consumption__curve-frame" ref={frameRef}>
        <svg
          width={width}
          height={HEIGHT}
          viewBox={`0 0 ${String(width)} ${String(HEIGHT)}`}
          role="img"
          aria-label={CURVE_ARIA}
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
                {formatTokens(value)}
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
          {count > 0 ? <polygon className="consumption__curve-area" points={areaPoints} /> : null}
          {count > 0 ? <polyline className="consumption__curve-line" points={linePoints} /> : null}
          {maxCost > 0
            ? points.map((point: CallPoint, position: number): ReactElement => {
                const height: number = (point.usd / maxCost) * BARS_MAX_HEIGHT;
                return (
                  <rect
                    key={point.index}
                    className="consumption__curve-bar"
                    x={xAt(position) - barWidth / 2}
                    y={BARS_BASELINE - height}
                    width={barWidth}
                    height={height}
                  />
                );
              })
            : null}
          {points.map((point: CallPoint, position: number): ReactElement | null => {
            if (point.index % every !== 0) {
              return null;
            }
            return (
              <text
                key={point.index}
                className="consumption__curve-axis"
                x={xAt(position)}
                y={LABEL_Y}
                textAnchor="middle"
              >
                #{point.index}
              </text>
            );
          })}
          {receipt.compactions.map((entry): ReactElement => {
            const x: number = xAt(positionOfCall(entry.atCall));
            return (
              <g key={`compaction-${String(entry.atCall)}`}>
                <line
                  className="consumption__curve-mark consumption__curve-mark--compaction"
                  x1={x}
                  x2={x}
                  y1={PLOT_TOP}
                  y2={BARS_BASELINE}
                />
                <text
                  className="consumption__curve-mark-text consumption__curve-mark-text--compaction"
                  x={x - MARK_TEXT_GAP}
                  y={PLOT_TOP + MARK_TEXT_GAP + 8}
                  textAnchor="end"
                >
                  {CURVE_COMPACTION_MARK}
                </text>
              </g>
            );
          })}
          {receipt.rewrites.map((entry): ReactElement => {
            const x: number = xAt(positionOfCall(entry.atCall));
            return (
              <g key={`rewrite-${String(entry.atCall)}`}>
                <line
                  className="consumption__curve-mark consumption__curve-mark--rewrite"
                  x1={x}
                  x2={x}
                  y1={PLOT_TOP}
                  y2={BARS_BASELINE}
                />
                <text
                  className="consumption__curve-mark-text consumption__curve-mark-text--rewrite"
                  x={x + MARK_TEXT_GAP}
                  y={MARK_TEXT_Y + 14}
                >
                  {rewriteMarkText(entry.reason)}
                </text>
              </g>
            );
          })}
          {pins.map((block: ReceiptBlock, rank: number): ReactElement => {
            const position: number = positionOfCall(block.atCall);
            const context: number = points[position]?.context ?? 0;
            return (
              <g key={`pin-${String(rank)}`}>
                <title>
                  {pinTitle(
                    rank + 1,
                    block.label,
                    formatTokens(block.tokens),
                    formatUsd(block.usd),
                  )}
                </title>
                <circle
                  className="consumption__curve-pin"
                  cx={xAt(position)}
                  cy={yAt(context)}
                  r={PIN_RADIUS}
                />
                <text
                  className="consumption__curve-pin-text"
                  x={xAt(position)}
                  y={yAt(context) + 3}
                  textAnchor="middle"
                >
                  {rank + 1}
                </text>
              </g>
            );
          })}
          {hover === null ? null : (
            <line
              className="consumption__curve-hover"
              x1={xAt(hover)}
              x2={xAt(hover)}
              y1={PLOT_TOP}
              y2={BARS_BASELINE}
            />
          )}
        </svg>
        {hovered === undefined || hover === null ? null : (
          <div
            className="consumption__curve-tip"
            style={{ left: Math.min(Math.max(0, xAt(hover) - 80), Math.max(0, width - 240)) }}
          >
            {curveTip(
              hovered.index,
              formatModelName(hovered.model),
              formatTokens(hovered.context),
              formatUsd(hovered.usd),
            )}
          </div>
        )}
      </div>
      <ul className="consumption__legend">
        <li className="consumption__legend-item">
          <span className="consumption__dot consumption__dot--context" />
          {CURVE_LEGEND_CONTEXT}
        </li>
        <li className="consumption__legend-item">
          <span className="consumption__dot consumption__dot--cost" />
          {CURVE_LEGEND_COST}
        </li>
        <li className="consumption__legend-item">
          <span className="consumption__dot consumption__dot--mark" />
          {CURVE_LEGEND_MARKS}
        </li>
        {pins.length > 0 ? (
          <li className="consumption__legend-item">
            <span className="consumption__dot consumption__dot--pin" />
            {CURVE_LEGEND_PINS}
          </li>
        ) : null}
      </ul>
    </div>
  );
}
