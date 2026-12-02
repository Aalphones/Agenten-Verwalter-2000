import type { ForecastKind } from '@/lib/bindings/ForecastKind';

export const OVERVIEW_TITLE = 'Sessions';
export const LOAD_ERROR = 'Sessions nicht ladbar';
export const NO_VALUE = '—';
export const SORT_LABEL = 'Sortiert nach';
export const OTHER_DEVICES = 'Andere Geräte und claude.ai';
export const FOOT_NOTE = 'Kosten = API-Gegenwert · Anteil = Näherung';
export const ORPHANS_TITLE = 'Waisen ohne Verwalter';
export const ACTIVE_TITLE = 'Aktiv';
export const ENDED_TITLE = 'Beendet heute';
export const SHOW_LESS = 'Weniger';
export const UNKNOWN_PROJECT = 'Unbekanntes Vorhaben';
export const NO_SESSIONS = 'Heute läuft und lief keine Session.';
export const RETIRE_LABEL = 'Ausschalten';
export const CACHE_COLD_TITLE =
  'Zwischenspeicher abgelaufen oder für ein anderes Modell: die nächste Nachricht schreibt den Verlauf neu und kostet mehr.';
export const SETTING_ON_TEXT = 'An: Session-Zahl in der Seitenleiste';
export const SETTING_OFF_TEXT = 'Aus: keine Session-Zahl in der Seitenleiste';
export const SETTING_INFO =
  'Zeigt in der Seitenleiste die Zahl der Sessions mit laufendem Agenten. Ein Klick öffnet eine Tabelle mit RAM, Kosten, Kosten pro Minute, Anteil am Kontingent, Kontext, Zwischenspeicher, Modell und Laufzeit je Session.';

/** Reihenfolge der Sortier-Schalter. */
export const SORT_KEYS = ['ram', 'cost', 'tempo', 'context'] as const;
export type SortKey = (typeof SORT_KEYS)[number];
export const DEFAULT_SORT: SortKey = 'cost';

export const SORT_LABELS: Record<SortKey, string> = {
  ram: 'RAM',
  cost: 'Kosten',
  tempo: 'Tempo',
  context: 'Kontext',
};

export const FORECAST_TITLES: Record<ForecastKind, string> = {
  ok: 'Reicht bis zum Reset',
  caution: 'Wird knapp',
  critical: 'Läuft vor dem Reset ins Limit',
};

const MS_PER_MINUTE = 60_000;
const MINUTES_PER_HOUR = 60;

export function tileTitle(count: number): string {
  const noun: string = count === 1 ? 'Session' : 'Sessions';
  return `${String(count)} ${noun} mit laufendem Agenten — Klick für Übersicht`;
}

export function limitTileTitle(clock: string): string {
  return `Prognose: Limit um ${clock}, vor dem Reset`;
}

export function activeLabel(active: number, responding: number): string {
  return `${String(active)} · ${String(responding)} antworten`;
}

export function projectSub(active: number, ended: number, responding: number): string {
  return [
    `${String(active)} aktiv`,
    `${String(ended)} beendet`,
    `${String(responding)} antwortet`,
  ].join(' · ');
}

export function showSessionsLabel(count: number): string {
  return `${String(count)} ${count === 1 ? 'Session' : 'Sessions'} zeigen`;
}

export function moreEndedLabel(count: number): string {
  return `${String(count)} weitere beendete zeigen`;
}

export function sectionSummary(count: number, usd: number, share: number | null): string {
  return [String(count), formatUsd(usd), share === null ? null : formatPercent(share)]
    .filter((part: string | null): part is string => part !== null)
    .join(' · ');
}

export function formatUsd(usd: number): string {
  return `${usd.toLocaleString('de-DE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} $`;
}

export function formatRate(usdPerMin: number): string {
  return `+${usdPerMin.toLocaleString('de-DE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} $/min`;
}

export function formatPercent(value: number): string {
  const digits: number = value > 0 && value < 10 ? 1 : 0;
  return `${value.toLocaleString('de-DE', { minimumFractionDigits: digits, maximumFractionDigits: digits })} %`;
}

export function formatTempo(percentPerMinute: number): string {
  return `${percentPerMinute.toLocaleString('de-DE', { minimumFractionDigits: 2, maximumFractionDigits: 2 })} %/min`;
}

/** „12 Min“, „1 h 05 min“. */
export function formatRuntime(milliseconds: number): string {
  const minutes: number = Math.max(0, Math.round(milliseconds / MS_PER_MINUTE));
  if (minutes < MINUTES_PER_HOUR) {
    return `${String(minutes)} Min`;
  }
  const rest: number = minutes % MINUTES_PER_HOUR;
  return `${String(Math.floor(minutes / MINUTES_PER_HOUR))} h ${String(rest).padStart(2, '0')} min`;
}

export function endedMeta(clock: string, model: string, isJustNow: boolean): string {
  return `${isJustNow ? 'beendet gerade eben' : `beendet ${clock}`} · ${model}`;
}

export function endedTitle(model: string, runningMs: number): string {
  return `${model} · Laufzeit ${formatRuntime(runningMs)}`;
}

export function cacheWarmText(minutes: number): string {
  return `warm · ${String(minutes)} Min`;
}

export function cacheWarmTitle(minutes: number): string {
  return `Zwischenspeicher warm: die nächste Nachricht ist in den nächsten ${String(minutes)} Min günstig.`;
}
