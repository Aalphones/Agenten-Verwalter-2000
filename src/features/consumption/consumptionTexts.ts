/** Alle Texte der Verbrauchs-Ansicht. */

export const CONSUMPTION_TITLE = 'Verbrauch';
export const MENU_LABEL = 'Verbrauch';
export const MENU_TITLE = 'Verbrauchsbeleg dieser Session: wohin die Kosten gingen';
export const IMPLEMENTATION_MENU_TITLE = 'Verbrauchsbeleg dieser Umsetzung: Kosten der Stationen';
export const CLOSE_LABEL = 'Schließen';
export const CLOSE_TITLE = 'Zurück zum Chat';
export const RECALCULATE_LABEL = 'Neu berechnen';
export const RECALCULATE_TITLE = 'Verlauf neu einlesen und rechnen';
export const TOC_LABEL = 'Abschnitte';

export const LOADING_TITLE = 'Beleg wird berechnet';
export const LOADING_TEXT = 'Liest den Verlauf der Kommandozeile …';
export const ERROR_TITLE = 'Beleg nicht berechenbar';

export const SECTION_OVERVIEW = 'Überblick';
export const SECTION_THEMES = 'Verteilung';
export const SECTION_CURVE = 'Verlauf';
export const SECTION_TOP = 'Teuerste Blöcke';
export const SECTION_REPEATED = 'Mehrfach gelesen';
export const SECTION_SUBAGENTS = 'Unteragenten';
export const SECTION_OWN_RUNS = 'Läufe des Verwalters';

export const THEMES_HEADING = 'Wohin die Kosten gingen';
export const CURVE_HEADING = 'Kontext je Aufruf';

export const KPI_USD = 'API-Gegenwert';
export const KPI_CALLS = 'Aufrufe';
export const KPI_MODEL = 'Modell';
export const KPI_START = 'Startkontext';
export const KPI_PEAK = 'Spitze';
export const KPI_COMPACTIONS = 'Zusammenfassungen';
export const KPI_REWRITES = 'Cache neu geschrieben';
export const ESTIMATED_LABEL = 'geschätzt';
export const HIGH_LABEL = 'über dem Üblichen';

export const HELP_LABEL = 'Erklärung';
export const HELP_USD =
  'Was dieselben Aufrufe über die Programmierschnittstelle gekostet hätten, nach den Listenpreisen. Mit einem Abo zahlst du das nicht, die Zahl misst den Verbrauch. Enthalten sind Unteragenten und Läufe des Verwalters.';
export const HELP_BILLING =
  'Cache lesen = jeder Aufruf liest den ganzen bisherigen Kontext erneut (10 % des Eingabepreises). Das ist meist der größte Posten: was früh im Kontext landet, zahlt bei jedem späteren Aufruf mit.';
export const HELP_CARRIED =
  'In so vielen späteren Aufrufen erneut gelesen, bis zur nächsten Zusammenfassung.';
export const HELP_COMPARISON =
  'Median der Sessions gleicher Stufe und gleichen Modells aus den 30 Tagen davor; „über dem Üblichen“ heißt: im oberen Viertel.';

export const BILLING_PREFIX = 'Abrechnung:';
export const BILLING_READ = 'Cache lesen';
export const BILLING_WRITE = 'Cache schreiben';
export const BILLING_OUTPUT = 'Ausgabe';
export const BILLING_THINKING = 'davon Denken';
export const BILLING_INPUT = 'Eingabe';

export const COLUMN_ITEM = 'Posten';
export const COLUMN_BLOCK = 'Block';
export const COLUMN_KIND = 'Art';
export const COLUMN_TOKENS = 'Tokens';
export const COLUMN_FROM_CALL = 'ab Aufruf';
export const COLUMN_CARRIED = 'mitgeschleppt';
export const COLUMN_COST = 'Kosten';
export const COLUMN_SHARE = 'Anteil';
export const COLUMN_FILE = 'Datei';
export const COLUMN_READ = 'gelesen';
export const COLUMN_TOKENS_TOTAL = 'Tokens zusammen';
export const COLUMN_TASK = 'Auftrag';
export const COLUMN_MODEL = 'Modell';
export const COLUMN_CALLS = 'Aufrufe';
export const COLUMN_PEAK = 'Spitze';
export const COLUMN_PURPOSE = 'Zweck';
export const COLUMN_RUNS = 'Läufe';
export const SUM_LABEL = 'Summe';

export const THEME_BASE_NAME = 'Grundlast';
export const THEME_BASE_LABEL = 'Grundlast (jeder Aufruf)';
export const EXPAND_LABEL = 'aufklappen';
export const COLLAPSE_LABEL = 'zuklappen';

export const SUBAGENTS_NOTE =
  'Ihr Ergebnis im Hauptverlauf steht unter „Unteragenten · Ergebnis im Hauptverlauf“ in der Verteilung.';
export const OWN_RUNS_NOTE =
  'Läufe, die der Verwalter selbst startet. Sie haben keinen Verlauf; der Verwalter zählt sie seit Einführung des Belegs mit.';
export const OWN_RUNS_NO_AMOUNT = 'ohne Betrag';

export const CURVE_ARIA = 'Kontext und Kosten je Aufruf';
export const CURVE_COMPACTION_MARK = 'zusammengefasst';
export const CURVE_LEGEND_CONTEXT = 'Kontext';
export const CURVE_LEGEND_COST = 'Kosten des Aufrufs';
export const CURVE_LEGEND_MARKS = 'Zusammenfassung / Cache neu';
export const CURVE_LEGEND_PINS = 'teuerste Blöcke 1–5';
export const STACK_ARIA = 'Verteilung der Kosten';

export const TOP_COUNT = 20;
export const REPEATED_COUNT = 10;
export const PIN_COUNT = 5;
export const LEGEND_MIN_SHARE = 0.005;
export const COLORED_THEMES = 6;
export const REST_COLOR_INDEX = 7;

export function calledText(number: number): string {
  return `läuft · Stand nach Aufruf #${String(number)}`;
}

export function computedText(clock: string): string {
  return `berechnet ${clock} aus dem Verlauf der Kommandozeile`;
}

export function moreText(count: number): string {
  return `… weitere ${String(count)}`;
}

export function subagentsOfText(count: number, usd: string): string {
  return `davon ${String(count)} Unteragenten ${usd}`;
}

export function baseOfText(tokens: string): string {
  return `davon Grundlast ${tokens}`;
}

export function compactionAtText(tokens: string): string {
  return `bei ${tokens}`;
}

export function comparisonText(median: string, count: number): string {
  return `Median ${median} · n ${String(count)}`;
}

export function comparisonTitle(count: number, upper: string): string {
  return `Median der ${String(count)} Sessions gleicher Stufe und gleichen Modells aus den 30 Tagen davor; oberes Viertel ab ${upper}`;
}

export function rewriteMarkText(reason: string): string {
  return `Cache neu (${reason})`;
}

export function pinTitle(rank: number, label: string, tokens: string, usd: string): string {
  return `${String(rank)}. ${label} · ${tokens} · ${usd}`;
}

export function curveTip(index: number, model: string, context: string, usd: string): string {
  return `Aufruf #${String(index)} · ${model} / Kontext ${context} · Kosten ${usd}`;
}
