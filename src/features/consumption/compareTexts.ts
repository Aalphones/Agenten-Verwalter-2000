/** Alle Texte der Vergleichsansicht „Verbrauch über alle Sessions“. */

export const COMPARE_TITLE = 'Verbrauch über alle Sessions';
export const COMPARE_CLOSE_LABEL = 'Schließen';
export const COMPARE_CLOSE_TITLE = 'Zurück zur vorigen Ansicht';
export const COMPARE_TOC_LABEL = 'Abschnitte';
export const COMPARE_LOADING_TITLE = 'Vergleich wird geladen';
export const COMPARE_ERROR_TITLE = 'Vergleich nicht ladbar';
export const COMPARE_RETRY_LABEL = 'Erneut laden';
export const COMPARE_EMPTY_TEXT = 'Für diesen Filter gibt es keine Sessions.';

export const COMPARE_SECTION_OVERVIEW = 'Überblick';
export const COMPARE_SECTION_TREND = 'Verlauf';
export const COMPARE_SECTION_MARKS = 'Marken';
export const COMPARE_SECTION_SKILLS = 'Skills';

export const FILTER_RANGE_LABEL = 'Zeitraum';
export const FILTER_STAGE_LABEL = 'Stufe';
export const FILTER_MODEL_LABEL = 'Modell';

export interface FilterOption {
  value: string;
  label: string;
}

export interface RangeOption {
  days: number | null;
  label: string;
}

export const RANGE_OPTIONS: readonly RangeOption[] = [
  { days: 30, label: '30 Tage' },
  { days: 90, label: '90 Tage' },
  { days: null, label: 'alles' },
];

export const STAGE_OPTIONS: readonly FilterOption[] = [
  { value: 'all', label: 'alle Sessions' },
  { value: 'stations', label: 'alle Stationen' },
  { value: 'Session', label: 'einzelne Sessions' },
  { value: 'Umsetzung', label: 'Umsetzung' },
  { value: 'Fix-Runde', label: 'Fix-Runde' },
  { value: 'Abschluss', label: 'Abschluss' },
];

export const MODEL_ALL_VALUE = 'all';
export const MODEL_OPTIONS: readonly FilterOption[] = [
  { value: MODEL_ALL_VALUE, label: 'alle' },
  { value: 'opus', label: 'Opus' },
  { value: 'sonnet', label: 'Sonnet' },
  { value: 'fable', label: 'Fable' },
  { value: 'haiku', label: 'Haiku' },
];

export const COMPARE_KPI_SESSIONS = 'Sessions';
export const COMPARE_KPI_USD = 'API-Gegenwert';
export const COMPARE_KPI_MEDIAN_USD = 'Median je Session';
export const COMPARE_KPI_MEDIAN_CALL = 'Median je Aufruf';
export const COMPARE_KPI_MEDIAN_START = 'Median Startkontext';
export const COMPARE_KPI_OPUS = 'Opus-Anteil';
export const HELP_COMPARE_SESSIONS =
  'Sessions, die zum Filter passen, von allen Claude-Sessions auf diesem Rechner.';
export const HELP_COMPARE_USD =
  'Was alle gefilterten Sessions über die Programmierschnittstelle gekostet hätten, nach Listenpreisen. Mit einem Abo zahlst du das nicht, die Zahl misst den Verbrauch.';

export interface TrendMetric {
  key: string;
  label: string;
}

export const TREND_METRICS: readonly TrendMetric[] = [
  { key: 'usd', label: 'Kosten je Session' },
  { key: 'usd_per_call', label: 'Kosten je Aufruf' },
  { key: 'start', label: 'Startkontext' },
  { key: 'peak', label: 'Spitze' },
  { key: 'calls', label: 'Aufrufe' },
  { key: 'base_share', label: 'Anteil Grundlast' },
];
export const TREND_METRIC_LABEL = 'Kennzahl';
export const TREND_ARIA = 'Median je Woche mit Marken';
export const TREND_LEGEND_MEDIAN = 'Median je Woche';
export const TREND_LEGEND_BAND = 'mittlere Hälfte';
export const TREND_LEGEND_AUTO = 'Marke automatisch erkannt';
export const TREND_LEGEND_HAND = 'Marke von Hand';
export const TREND_NO_DATA = 'Für diese Kennzahl liegen noch keine Wochenwerte vor.';

export const MARKS_ADD_LABEL = 'Marke setzen';
export const MARKS_DIALOG_TITLE = 'Marke setzen';
export const MARKS_DATE_LABEL = 'Datum';
export const MARKS_TEXT_LABEL = 'Text';
export const MARKS_CANCEL_LABEL = 'Abbrechen';
export const MARKS_SAVE_LABEL = 'Speichern';
export const MARKS_SAVE_FAILED = 'Marke nicht gespeichert';
export const MARKS_EMPTY_TEXT = 'Noch keine Marken.';
export const MARKS_REMOVE_LABEL = 'Marke entfernen';
export const MARKS_REMOVED_TEXT = 'Marke entfernt';
export const MARKS_UNDO_LABEL = 'Rückgängig';
export const MARKS_UNDO_MS = 8000;
export const MARKS_HAND_LABEL = 'von Hand';
export const MARKS_TOO_FEW = 'zu wenig';
export const MARKS_COLUMN_MARK = 'Marke';
export const MARKS_COLUMN_CHANGE = 'Änderung';
export const MARKS_COLUMN_BEFORE = 'vorher';
export const MARKS_COLUMN_AFTER = 'nachher';
export const MARKS_COLUMN_N = 'n';
export const MARKS_COLUMN_EFFECT = 'Wirkung';
export const MARKS_NOTE =
  'Automatische Marken setzt der Verwalter, wenn die Größe eines Skills um mindestens 10 % oder die Grundlast um mindestens 8 % springt und der neue Stand zwei Tage hält. Marken am selben Tag teilen sich die Wirkung; der Vergleich zeigt einen Zusammenhang, keinen Beweis.';
export const HELP_EFFECT =
  'Median der Sessions in den 7 Tagen nach der Marke gegen die 7 Tage davor, nach dem gewählten Filter. Weniger als 3 Sessions je Seite: „zu wenig“.';
export const HELP_CHANGE =
  'Bei automatischen Marken die Größe in Tokens vor und nach dem Sprung; von Hand gesetzte Marken tragen keine Änderung.';

export const SKILLS_COLUMN_SKILL = 'Skill';
export const SKILLS_COLUMN_LOADS = 'Ladungen seit 1. des Vormonats';
export const SKILLS_COLUMN_NOW = 'jetzt';
export const SKILLS_COLUMN_BEFORE = 'vor der letzten Änderung';
export const SKILLS_COLUMN_CHANGE = 'Änderung';
export const SKILLS_COLUMN_DATE = 'geändert am';
export const SKILLS_EMPTY_TEXT = 'Keine Skills mit Größenangabe gefunden.';

export function compareSinceText(count: number, since: string, clock: string | null): string {
  const base: string = `${String(count)} Sessions seit ${since}`;
  if (clock === null) {
    return base;
  }
  return `${base} · zuletzt nachgerechnet ${clock}`;
}

export function backfillText(done: number, total: number): string {
  return `Verläufe nachrechnen · ${String(done)} von ${String(total)} Sessions · einmalig, danach nur neue`;
}

export function trendMetricLabel(key: string): string {
  return TREND_METRICS.find((entry: TrendMetric): boolean => entry.key === key)?.label ?? key;
}

export function marksHeading(metric: string): string {
  return `Marken · ${metric} 7 Tage vorher und nachher`;
}

export function trendTip(week: string, median: string, band: string, count: number): string {
  return `Woche ab ${week} · Median ${median} · mittlere Hälfte ${band} · n ${String(count)}`;
}

export function markFlagTitle(date: string, labels: readonly string[]): string {
  return `${date}: ${labels.join(' · ')}`;
}
