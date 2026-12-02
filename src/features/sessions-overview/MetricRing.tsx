import type { ReactElement } from 'react';
import { severityOf } from '@/lib/severity';
import type { Severity } from '@/lib/severity';

const RADIUS = 7.5;
const FULL = 100;

interface MetricRingProps {
  /** 0–100; darüber füllt der Ring ganz. */
  percent: number;
  /** `true`: grauer Ring ohne Stufenfarbe (beendete Sessions). */
  isMuted?: boolean;
}

/** Ring von 20 × 20 px, gefüllt wie `percent`; Farbe nach den Schwellen 60 / 80. */
export function MetricRing({ percent, isMuted = false }: MetricRingProps): ReactElement {
  const severity: Severity = severityOf(percent);
  const filled: number = Math.min(Math.max(percent, 0), FULL);
  return (
    <svg
      className={`metric-ring severity severity--${isMuted ? 'none' : severity}`}
      width="20"
      height="20"
      viewBox="0 0 20 20"
      aria-hidden="true"
    >
      <circle className="metric-ring__track" cx="10" cy="10" r={RADIUS} />
      <circle
        className="metric-ring__fill"
        cx="10"
        cy="10"
        r={RADIUS}
        pathLength={FULL}
        strokeDasharray={`${String(filled)} ${String(FULL)}`}
        transform="rotate(-90 10 10)"
      />
    </svg>
  );
}

const ICON_PROPS = {
  width: 14,
  height: 14,
  viewBox: '0 0 14 14',
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 1.3,
  strokeLinecap: 'round',
  strokeLinejoin: 'round',
  'aria-hidden': true,
} as const;

export function CoinIcon(): ReactElement {
  return (
    <svg {...ICON_PROPS}>
      <circle cx="7" cy="7" r="5.5" />
      <path d="M8.6 5.2C8.2 4.7 7.7 4.5 7 4.5c-.9 0-1.6.4-1.6 1.1 0 1.6 3.3.8 3.3 2.5 0 .7-.7 1.2-1.7 1.2-.8 0-1.4-.3-1.8-.8M7 3.4v7.2" />
    </svg>
  );
}

export function FlameIcon(): ReactElement {
  return (
    <svg {...ICON_PROPS}>
      <path d="M7 1.4c.4 2-1.9 3-1.9 5.1 0 .8.4 1.3.8 1.6-.1-1.1.5-1.9 1.1-2.4.3 1.2 1.7 1.8 1.7 3.4A2.7 2.7 0 0 1 7 12.6a3.2 3.2 0 0 1-3.2-3.2C3.8 5.7 7 4.6 7 1.4Z" />
    </svg>
  );
}

export function ClockIcon(): ReactElement {
  return (
    <svg {...ICON_PROPS}>
      <circle cx="7" cy="7" r="5.5" />
      <path d="M7 4v3.2l2 1.2" />
    </svg>
  );
}

export function PowerIcon(): ReactElement {
  return (
    <svg {...ICON_PROPS}>
      <path d="M7 1.8v4.6M4 3.9a4.6 4.6 0 1 0 6 0" />
    </svg>
  );
}

export function RobotIcon(): ReactElement {
  return (
    <svg {...ICON_PROPS}>
      <rect x="2" y="4" width="10" height="8" rx="2" />
      <path d="M7 1.5V4M5 8h.01M9 8h.01" />
    </svg>
  );
}
