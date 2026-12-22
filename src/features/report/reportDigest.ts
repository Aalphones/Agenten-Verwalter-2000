import type { FindingSeverity } from '@/lib/bindings/FindingSeverity';
import type { ImplementationView } from '@/lib/bindings/ImplementationView';
import type { PhaseView } from '@/lib/bindings/PhaseView';
import type { ReportBlock } from '@/lib/bindings/ReportBlock';
import type { ReportFinding } from '@/lib/bindings/ReportFinding';
import type { ReportNote } from '@/lib/bindings/ReportNote';
import type { ReportPhase } from '@/lib/bindings/ReportPhase';
import type { ReportPhaseState } from '@/lib/bindings/ReportPhaseState';
import type { ReportStop } from '@/lib/bindings/ReportStop';
import type { ReportView } from '@/lib/bindings/ReportView';
import type { StationState } from '@/lib/bindings/StationState';
import type { StationView } from '@/lib/bindings/StationView';
import { formatStamp } from '@/features/report/reportTexts';

/** Zustände der Abnahme-Station, in denen der Benutzer sie schon erwartet. */
const ACCEPTANCE_WAITING: readonly StationState[] = [
  'ready',
  'countdown',
  'waitsForMemory',
  'waitsForSlot',
  'starting',
  'running',
  'asking',
  'waitsForYou',
];

/** Zustände, in denen die Abnahme-Station auf den Benutzer wartet und „Abnehmen“ sie schließen darf. */
const ACCEPTABLE_STATES: readonly StationState[] = ['ready', 'waitsForYou'];

export type BarTone = 'work' | 'grow' | 'ready' | 'done';

export interface BarState {
  tone: BarTone;
  label: string;
}

/** Eine Phase des Berichts mit ihrer Stelle in der Plan-Folge. */
export function phasesBegun(report: ReportView): ReportPhase[] {
  return report.phases.filter((phase: ReportPhase) => phase.state !== 'notStarted');
}

/** Reihenfolge der Seiten: `null` ist der Überblick, danach die begonnenen Phasen. */
export function pageOrder(report: ReportView): (string | null)[] {
  return [null, ...phasesBegun(report).map((phase: ReportPhase) => phase.key)];
}

/** Der Stopp mit dieser Nummer; die Nummern haben Lücken, die Stelle im Array ist nicht die Nummer. */
export function stopByIndex(phase: ReportPhase, index: number): ReportStop | undefined {
  return phase.stops.find((stop: ReportStop) => stop.index === index);
}

function hasStarted(phase: PhaseView): boolean {
  return phase.stations.some(
    (station: StationView) => station.startedAt !== null || station.completedAt !== null,
  );
}

/** Wie `report::assemble::phase_state`: Stationen des Benutzers zählen nicht, solange die Phase andere hat. */
export function phaseStateOf(phase: PhaseView): ReportPhaseState {
  if (!hasStarted(phase)) {
    return 'notStarted';
  }
  const hasAgents: boolean = phase.stations.some((station: StationView) => !station.byUser);
  const isDone: boolean = phase.stations
    .filter((station: StationView) => !hasAgents || !station.byUser)
    .every((station: StationView) => station.completedAt !== null);
  return isDone ? 'done' : 'running';
}

/** „Review“ erscheint, sobald eine Phase begonnen hat. */
export function hasBegunPhase(implementation: ImplementationView): boolean {
  return implementation.phases.some((phase: PhaseView) => phaseStateOf(phase) !== 'notStarted');
}

/** Fertige Phasen, deren Seite noch nicht offen war. */
export function freshPhaseIds(
  implementation: ImplementationView,
  visited: readonly string[],
): string[] {
  return implementation.phases
    .filter((phase: PhaseView) => phaseStateOf(phase) === 'done' && !visited.includes(phase.id))
    .map((phase: PhaseView) => phase.id);
}

export function runningPhase(report: ReportView): ReportPhase | undefined {
  return report.phases.find((phase: ReportPhase) => phase.state === 'running');
}

function stationById(
  implementation: ImplementationView,
  stationId: string,
): StationView | undefined {
  for (const phase of implementation.phases) {
    const found: StationView | undefined = phase.stations.find(
      (station: StationView) => station.id === stationId,
    );
    if (found !== undefined) {
      return found;
    }
  }
  return undefined;
}

/**
 * Zustand der Abnahme-Station. Der Stand der Umsetzung ist neuer als der Bericht: der wird nur bei Berichts-Ereignissen
 * neu gelesen, ein Abschluss der Station löst keines aus.
 */
function acceptanceState(
  report: ReportView,
  implementation: ImplementationView,
): StationState | null {
  const acceptance = report.acceptance;
  if (acceptance === null) {
    return null;
  }
  return stationById(implementation, acceptance.stationId)?.state ?? acceptance.state;
}

/** Die Abnahme-Station, die „Abnehmen“ schließen darf: sie ist bereit oder wartet auf den Benutzer; sonst `null`. */
export function acceptableStationId(
  report: ReportView,
  implementation: ImplementationView,
): string | null {
  const state: StationState | null = acceptanceState(report, implementation);
  if (report.acceptance === null || state === null || !ACCEPTABLE_STATES.includes(state)) {
    return null;
  }
  return report.acceptance.stationId;
}

/** Nach der Abnahme gibt es keine neuen Kommentare mehr: Stationen lassen sich dann nicht mehr ergänzen. */
export function isAccepted(report: ReportView, implementation: ImplementationView): boolean {
  return acceptanceState(report, implementation) === 'done';
}

/** Zustand in der Leiste: wächst, wartet auf Abnahme, abgenommen oder in Arbeit. */
export function barState(report: ReportView, implementation: ImplementationView): BarState {
  const acceptance = report.acceptance;
  const acceptanceNow: StationState | null = acceptanceState(report, implementation);
  if (acceptance !== null && acceptanceNow === 'done') {
    const station: StationView | undefined = stationById(implementation, acceptance.stationId);
    const completedAt: number | null = station?.completedAt ?? null;
    const stamp: string = completedAt === null ? '' : ` · ${formatStamp(completedAt)}`;
    return { tone: 'done', label: `abgenommen${stamp}` };
  }
  const running: ReportPhase | undefined = runningPhase(report);
  if (running !== undefined) {
    return { tone: 'grow', label: `wächst · Phase ${running.key} läuft` };
  }
  if (acceptanceNow !== null && ACCEPTANCE_WAITING.includes(acceptanceNow)) {
    return { tone: 'ready', label: 'wartet auf Abnahme' };
  }
  return { tone: 'work', label: 'in Arbeit' };
}

/** „Umsetzung X · 3 von 5 Phasen · zuletzt 26.11. 10:12 von #11 Umsetzung“. */
export function barMeta(
  report: ReportView,
  implementationTitle: string,
  phasesTotal: number,
): string {
  const begun: ReportPhase[] = phasesBegun(report);
  const head = `Umsetzung ${implementationTitle} · ${String(begun.length)} von ${String(phasesTotal)} Phasen`;
  const running: ReportPhase | undefined = runningPhase(report);
  if (running !== undefined) {
    return `${head} · Phase ${running.key} schreibt gerade mit`;
  }
  const last: ReportPhase | undefined = begun[begun.length - 1];
  if (last === undefined || last.finishedAt === null) {
    return head;
  }
  return `${head} · zuletzt ${formatStamp(last.finishedAt)} von ${last.stationLabel}`;
}

/** Wie es um das Fazit der Umsetzung steht: da, wird geschrieben, kommt noch, fehlgeschlagen oder nie geschrieben. */
export type SummaryState = 'done' | 'writing' | 'pending' | 'failed' | 'missing';

export function summaryState(report: ReportView): SummaryState {
  if (report.summarizingSince !== null) {
    return 'writing';
  }
  if (report.summary !== null) {
    return 'done';
  }
  if (report.summaryError !== null) {
    return 'failed';
  }
  const isUnfinished: boolean = report.phases.some((phase: ReportPhase) => phase.state !== 'done');
  return isUnfinished ? 'pending' : 'missing';
}

export interface OverviewFacts {
  phasesBegun: number;
  phasesTotal: number;
  hasRunning: boolean;
  stops: number;
  commits: number;
  files: number;
  added: number;
  removed: number;
}

export function overviewFacts(report: ReportView): OverviewFacts {
  const begun: ReportPhase[] = phasesBegun(report);
  const commits = new Set<string>();
  let stops = 0;
  let files = 0;
  let added = 0;
  let removed = 0;
  for (const phase of begun) {
    stops += phase.stops.length;
    files += phase.files;
    added += phase.added;
    removed += phase.removed;
    for (const commit of phase.commits) {
      commits.add(commit);
    }
  }
  return {
    phasesBegun: begun.length,
    phasesTotal: report.phases.length,
    hasRunning: runningPhase(report) !== undefined,
    stops,
    commits: commits.size,
    files,
    added,
    removed,
  };
}

export interface ChecksSummary {
  /** Fertige Phasen mit Prüfwerten. */
  phases: number;
  chainGreen: number;
  testsPassed: number;
  testsFailed: number;
  withoutTests: string[];
}

/** Prüfwerte über die fertigen Phasen; eine laufende Phase zählt nicht, ihr Prüfketten-Aufruf kann noch laufen. */
export function checksSummary(report: ReportView): ChecksSummary {
  const summary: ChecksSummary = {
    phases: 0,
    chainGreen: 0,
    testsPassed: 0,
    testsFailed: 0,
    withoutTests: [],
  };
  for (const phase of report.phases) {
    if (phase.state !== 'done' || phase.checks === null) {
      continue;
    }
    summary.phases += 1;
    if (phase.checks.chain?.ok === true) {
      summary.chainGreen += 1;
    }
    if (phase.checks.tests === null) {
      summary.withoutTests.push(phase.key);
    } else {
      summary.testsPassed += phase.checks.tests.passed;
      summary.testsFailed += phase.checks.tests.failed;
    }
  }
  return summary;
}

export function notesOfBlock(block: ReportBlock): readonly ReportNote[] {
  if (block.type === 'code') {
    return block.notes;
  }
  return [];
}

const HEADLINE_MAX = 90;
const SENTENCE_END = /[.!?](\s|$)|\n/;

/** Schlagzeile eines Eintrags; ältere Einträge haben keine, dann gilt der erste Satz des Texts. */
export function headlineOf(headline: string | null, text: string): string {
  if (headline !== null && headline.trim() !== '') {
    return headline.trim();
  }
  const trimmed: string = text.trim();
  const end: number = trimmed.search(SENTENCE_END);
  const sentence: string = end === -1 ? trimmed : trimmed.slice(0, end + 1).trim();
  if (sentence.length <= HEADLINE_MAX) {
    return sentence;
  }
  return `${sentence.slice(0, HEADLINE_MAX - 1).trimEnd()}…`;
}

/** Schlagzeile und übriger Text einer Notiz; ohne eigene Schlagzeile wird der erste Satz abgetrennt. */
export function splitNote(headline: string | null, text: string): { head: string; rest: string } {
  const trimmed: string = text.trim();
  if (headline !== null && headline.trim() !== '') {
    return { head: headline.trim(), rest: trimmed };
  }
  const head: string = headlineOf(null, trimmed);
  if (head.endsWith('…')) {
    return { head, rest: `… ${trimmed.slice(head.length - 1).trim()}` };
  }
  return { head, rest: trimmed.slice(head.length).trim() };
}

export interface RiskItem {
  phaseKey: string;
  stop: ReportStop;
  headline: string;
  /** Datei des Code-Blocks, an dem die Anmerkung hängt; leer ohne Block. */
  path: string | null;
}

/** Risiko-Anmerkungen am Code, gesammelt über alle Stopps. */
export function riskItems(report: ReportView): RiskItem[] {
  const items: RiskItem[] = [];
  for (const phase of phasesBegun(report)) {
    for (const stop of phase.stops) {
      for (const block of stop.blocks) {
        for (const note of notesOfBlock(block)) {
          if (note.kind === 'risk') {
            items.push({
              phaseKey: phase.key,
              stop,
              headline: headlineOf(note.headline, note.text),
              path: block.type === 'code' ? block.path : null,
            });
          }
        }
      }
    }
  }
  return items;
}

/** Ein Stopp gehört unter „Zu prüfen“: so gewichtet, aus dem Diff gebaut (unerklärter Code) oder mit Risiko. */
function isCheckStop(stop: ReportStop): boolean {
  if (stop.weight === 'check' || stop.derived) {
    return true;
  }
  return stop.blocks.some((block: ReportBlock) =>
    notesOfBlock(block).some((note: ReportNote) => note.kind === 'risk' || note.kind === 'finding'),
  );
}

export interface StopCounts {
  /** Die Ordnung kennt Gewichte; ohne sie gibt es kein „zu prüfen“ und kein „Routine“. */
  isWeighted: boolean;
  check: number;
  routine: number;
}

export interface SplitStops {
  isWeighted: boolean;
  /** Unter „Zu prüfen“; ohne Gewichte leer. */
  check: ReportStop[];
  /** In der Sammelkarte „weitere Stellen“; ohne Gewichte leer. */
  routine: ReportStop[];
}

/** Teilt die Stopps der Phase in „zu prüfen“ und „Routine“; ein Stopp mit offenem Befund der Review zählt mit. */
export function splitStops(phase: ReportPhase): SplitStops {
  const isWeighted: boolean = phase.stops.some((stop: ReportStop) => stop.weight !== null);
  if (!isWeighted) {
    return { isWeighted, check: [], routine: [] };
  }
  const flagged = new Set<number>(
    (phase.review?.open ?? [])
      .map((finding: ReportFinding) => finding.stop)
      .filter((stop: number | null): stop is number => stop !== null),
  );
  const check: ReportStop[] = [];
  const routine: ReportStop[] = [];
  for (const stop of phase.stops) {
    (isCheckStop(stop) || flagged.has(stop.index) ? check : routine).push(stop);
  }
  return { isWeighted, check, routine };
}

/** Zählt die Stopps der Phase nach „zu prüfen“ und „Routine“. */
export function stopCounts(phase: ReportPhase): StopCounts {
  const { isWeighted, check, routine } = splitStops(phase);
  return { isWeighted, check: check.length, routine: routine.length };
}

/** Schwere eines Befunds der Review nach seinem Eintrag; für die Randnotiz eines Befunds im Code. */
export function severityByEntry(phase: ReportPhase): ReadonlyMap<number, FindingSeverity> {
  const map = new Map<number, FindingSeverity>();
  for (const finding of [...(phase.review?.open ?? []), ...(phase.review?.resolved ?? [])]) {
    if (finding.severity !== null) {
      map.set(finding.entry, finding.severity);
    }
  }
  return map;
}

export interface OpenFinding {
  phase: ReportPhase;
  by: string;
  finding: ReportFinding;
  headline: string;
}

export function openFindings(report: ReportView): OpenFinding[] {
  const items: OpenFinding[] = [];
  for (const phase of phasesBegun(report)) {
    if (phase.review === null) {
      continue;
    }
    for (const finding of phase.review.open) {
      items.push({
        phase,
        by: phase.review.by,
        finding,
        headline: headlineOf(finding.headline, finding.text),
      });
    }
  }
  return items;
}

/** Eine Stelle, an die der Code-Block eines Stopps springen kann: der erste Stopp der Phase mit dieser Datei. */
export function stopOfFile(
  phase: ReportPhase,
  repositoryKey: string,
  path: string,
): ReportStop | undefined {
  return phase.stops.find((stop: ReportStop) =>
    stop.blocks.some(
      (block: ReportBlock) =>
        block.type === 'code' && block.repositoryKey === repositoryKey && block.path === path,
    ),
  );
}

/** Bereich einer Phase für flüchtigen Zustand: `<Umsetzung>:<Phase>`. */
export function scopeOf(implementationId: string, phaseId: string): string {
  return `${implementationId}:${phaseId}`;
}

/** Schlüssel eines Eintrags im flüchtigen Store: `<Bereich>:n<Nummer>`. */
export function entryKey(scope: string, entry: number): string {
  return `${scope}:n${String(entry)}`;
}
