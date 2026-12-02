import { formatClock, formatPercent, formatTokens } from '@/features/context/formatTokens';

const CENTS_PER_DOLLAR = 100;
const WHOLE_DOLLAR_FROM = 100;
const SHARE_WHOLE_FROM = 0.1;
const PERCENT = 100;
const MODEL_PREFIX = 'claude-';
const MODEL_MIN_PARTS = 3;

const WHOLE_NUMBER = new Intl.NumberFormat('de-DE');
const TWO_DECIMALS = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

/** „12,34 $“, ab 100 Dollar ohne Cent: „1.234 $“. */
export function formatUsd(dollars: number): string {
  if (dollars >= WHOLE_DOLLAR_FROM) {
    return `${WHOLE_NUMBER.format(Math.round(dollars))} $`;
  }
  return `${TWO_DECIMALS.format(dollars)} $`;
}

/** „4,25 ct“ für Beträge unter einem Dollar. */
export function formatCents(dollars: number): string {
  return `${TWO_DECIMALS.format(dollars * CENTS_PER_DOLLAR)} ct`;
}

/** Ganze Zahl mit Tausenderpunkt. */
export function formatCount(value: number): string {
  return WHOLE_NUMBER.format(Math.round(value));
}

/** Anteil von 0 bis 1 als Prozent: ab 10 % ganz, darunter mit einer Stelle. */
export function formatShare(share: number): string {
  if (share >= SHARE_WHOLE_FROM) {
    return formatPercent(share * PERCENT, 0);
  }
  return formatPercent(share * PERCENT, 1);
}

/** „claude-opus-4-8“ → „Opus 4.8“; unbekannte Formen ohne Vorsilbe. */
export function formatModelName(model: string): string {
  let bare: string = model;
  if (model.startsWith(MODEL_PREFIX)) {
    bare = model.slice(MODEL_PREFIX.length);
  }
  const parts: string[] = bare.split('-');
  if (parts.length < MODEL_MIN_PARTS) {
    return bare;
  }
  const family: string = parts[0] ?? '';
  return `${family.charAt(0).toUpperCase()}${family.slice(1)} ${parts.slice(1).join('.')}`;
}

/** Wert einer Kennzahl der Vergleichszeile. */
export function formatMetric(metric: string, value: number): string {
  switch (metric) {
    case 'usd':
      return formatUsd(value);
    case 'start':
    case 'peak':
      return formatTokens(value);
    default:
      return formatCount(value);
  }
}

/** Wert einer Kennzahl der Vergleichsansicht: Cent je Aufruf, Anteil als Prozent. */
export function formatTrendValue(metric: string, value: number): string {
  switch (metric) {
    case 'usd_per_call':
      return formatCents(value);
    case 'base_share':
      return formatShare(value);
    default:
      return formatMetric(metric, value);
  }
}

/** Änderung als Anteil: „−16 %“ oder „+12 %“ mit Minuszeichen. */
export function formatDelta(delta: number): string {
  const percent: number = Math.round(delta * PERCENT);
  if (percent === 0) {
    return '±0 %';
  }
  const sign: string = percent < 0 ? '−' : '+';
  return `${sign}${WHOLE_NUMBER.format(Math.abs(percent))} %`;
}

export { formatClock, formatTokens };
