import type { ReactElement } from 'react';

const STROKE_WIDTH = 1.3;

interface IconProps {
  size?: number | undefined;
}

const DEFAULT_SIZE = 13;

function Icon({
  size = DEFAULT_SIZE,
  children,
}: IconProps & { children: ReactElement | ReactElement[] }): ReactElement {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 14 14"
      fill="none"
      stroke="currentColor"
      strokeWidth={STROKE_WIDTH}
      strokeLinejoin="round"
      strokeLinecap="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export function ReceiptIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <path d="M3 1.8h8v10.4l-1.6-1-1.2 1-1.2-1-1.2 1-1.2-1L3 12.2z" />
      <path d="M5 4.6h4M5 6.8h4M5 9h2.4" />
    </Icon>
  );
}

export function ChevronIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <path d="M5 3l4 4-4 4" />
    </Icon>
  );
}

export function OverviewIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <rect x="2" y="2" width="4" height="4" rx="1" />
      <rect x="8" y="2" width="4" height="4" rx="1" />
      <rect x="2" y="8" width="4" height="4" rx="1" />
      <rect x="8" y="8" width="4" height="4" rx="1" />
    </Icon>
  );
}

export function SplitIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <circle cx="7" cy="7" r="5" />
      <path d="M7 2v5l3.6 3.6" />
    </Icon>
  );
}

export function CurveIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <path d="M2 12V2M2 12h10" />
      <path d="M4 9l2.5-3 2 1.5L11 4" />
    </Icon>
  );
}

export function TopIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <path d="M3 11V8M7 11V3M11 11V6" />
    </Icon>
  );
}

export function RepeatIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <path d="M2.5 6.5V5a2 2 0 0 1 2-2H11l-1.6-1.6M11.5 7.5V9a2 2 0 0 1-2 2H3l1.6 1.6" />
    </Icon>
  );
}

export function AgentsIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <circle cx="7" cy="4" r="2" />
      <circle cx="3.5" cy="10.5" r="1.7" />
      <circle cx="10.5" cy="10.5" r="1.7" />
      <path d="M7 6v1.5M7 7.5L4.3 9M7 7.5l2.7 1.5" />
    </Icon>
  );
}

export function GearIcon({ size }: IconProps): ReactElement {
  return (
    <Icon size={size}>
      <circle cx="7" cy="7" r="2" />
      <path d="M7 1.5v1.6M7 10.9v1.6M1.5 7h1.6M10.9 7h1.6M3.1 3.1l1.1 1.1M9.8 9.8l1.1 1.1M3.1 10.9l1.1-1.1M9.8 4.2l1.1-1.1" />
    </Icon>
  );
}
