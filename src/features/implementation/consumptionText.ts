import { formatShare } from '@/features/consumption/formatConsumption';
import { formatThousands } from '@/features/context/formatTokens';
import type { ImplementationConsumption } from '@/lib/bindings/ImplementationConsumption';
import type { StationConsumption } from '@/lib/bindings/StationConsumption';
import type { StationState } from '@/lib/bindings/StationState';

/** Auswertungszustände einer Station (`StationConsumption.state`). */
export const CONSUMPTION_DONE = 'done';
export const CONSUMPTION_NOT_STARTED = 'not_started';

export const COST_LABEL = 'Verbrauch';
export const EXPECTED_LABEL = 'Erwartung';
export const EXPECTED_TITLE = 'Mittlerer Preis bisheriger Läufe dieser Stufe.';
export const COMPACTION_TITLE = 'Der Agent hat seinen Kontext zusammengefasst, weil er voll war.';
export const NO_COST_TEXT = 'Kein Verbrauch ermittelbar (andere Betriebsart oder kein Verlauf).';
export const TOTAL_LABEL = 'Verbrauch der Umsetzung bisher';

const PERCENT = 100;
const METER_HEADROOM = 1.25;
const FACTOR_FORMAT = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 1,
  maximumFractionDigits: 1,
});
const USD_FORMAT = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});
const WHOLE_FORMAT = new Intl.NumberFormat('de-DE');

/** Stationszustände, in denen eine Erwartung gezeigt wird: noch keine Session, Start steht aus. */
const OPEN_STATES: readonly StationState[] = [
  'pending',
  'ready',
  'countdown',
  'waitsForMemory',
  'waitsForSlot',
];

export type FactorTone = 'high' | 'low' | 'normal';

export interface ExpectedCost {
  medianUsd: number;
  runs: number;
}

export interface MeterGeometry {
  fillPercent: number;
  medianPercent: number;
}

/** „$ 4,92“ wie in der Karte (das Dollarzeichen steht vorn). */
export function costUsd(dollars: number): string {
  return `$ ${USD_FORMAT.format(dollars)}`;
}

/** „58 Aufrufe“, „1 Aufruf“. */
export function callsText(calls: number): string {
  return calls === 1 ? '1 Aufruf' : `${WHOLE_FORMAT.format(calls)} Aufrufe`;
}

/** „Kontext-Spitze 142k“. */
export function peakContextText(peakContext: number): string {
  return `Kontext-Spitze ${formatThousands(peakContext)}`;
}

/** „1 Verdichtung“, „3 Verdichtungen“. */
export function compactionsText(compactions: number): string {
  return compactions === 1 ? '1 Verdichtung' : `${String(compactions)} Verdichtungen`;
}

/** Wie viel teurer oder billiger die Station als der Median ihrer Stufe ist; `null` ohne Median. */
export function costFactor(consumption: StationConsumption): number | null {
  if (consumption.vsStage === null || consumption.vsStageMedianUsd === null) {
    return null;
  }
  return 1 + consumption.vsStage;
}

/** „2,3 × Median“. */
export function factorText(factor: number): string {
  return `${FACTOR_FORMAT.format(factor)} × Median`;
}

export function factorTitle(runs: number | null): string {
  const basis: string = runs === null ? '' : ` (Median aus ${String(runs)} Läufen)`;
  return `So viel teurer oder billiger als der mittlere Lauf dieser Stufe${basis}.`;
}

/** Amber bei „über dem Üblichen“, grün bei höchstens dem Median, sonst Standardfarbe. */
export function factorTone(consumption: StationConsumption, factor: number): FactorTone {
  if (consumption.vsStageHigh) {
    return 'high';
  }
  return factor <= 1 ? 'low' : 'normal';
}

/** Der Balken endet bei 125 % des größeren Werts, der Median-Strich sitzt anteilig darauf. */
export function meterGeometry(usd: number, medianUsd: number): MeterGeometry {
  const scale: number = Math.max(usd, medianUsd) * METER_HEADROOM;
  if (scale <= 0) {
    return { fillPercent: 0, medianPercent: 0 };
  }
  return {
    fillPercent: (usd / scale) * PERCENT,
    medianPercent: (medianUsd / scale) * PERCENT,
  };
}

/** Hilfetext an der Zeile: „Kontext-Spitze 142k, Verdichtungen 1, Hauptthema X (45 %)“. */
export function costLineTitle(consumption: StationConsumption): string {
  const parts: string[] = [
    peakContextText(consumption.peakContext),
    `Verdichtungen ${String(consumption.compactions)}`,
  ];
  if (consumption.topTheme !== null) {
    parts.push(`Hauptthema ${consumption.topTheme} (${formatShare(consumption.topThemeShare)})`);
  }
  return parts.join(', ');
}

/** Ob die Karte statt der Verbrauchszeile eine Erwartung zeigen darf. */
export function isOpenState(state: StationState): boolean {
  return OPEN_STATES.includes(state);
}

/** Median der Stufe für eine offene Station: der Median der ersten Station dieser Stufe, die einen hat.
 *  Er hängt je Station von Modellfamilie und Zeitpunkt ab, deshalb zählt die mit der niedrigsten
 *  Sitzungsnummer. `null`, wenn keine Station der Stufe einen Median hat. */
export function expectedCost(
  consumption: ImplementationConsumption | null,
  stage: string,
): ExpectedCost | null {
  if (consumption === null) {
    return null;
  }
  const candidates: StationConsumption[] = consumption.stations
    .filter(
      (line: StationConsumption) =>
        line.stage === stage && line.vsStageMedianUsd !== null && line.vsStageN !== null,
    )
    .sort(
      (first: StationConsumption, second: StationConsumption) =>
        (first.sessionNumber ?? Number.MAX_SAFE_INTEGER) -
        (second.sessionNumber ?? Number.MAX_SAFE_INTEGER),
    );
  const chosen: StationConsumption | undefined = candidates[0];
  if (chosen === undefined || chosen.vsStageMedianUsd === null || chosen.vsStageN === null) {
    return null;
  }
  return { medianUsd: chosen.vsStageMedianUsd, runs: chosen.vsStageN };
}

/** „Erwartung ≈ $ 2,14 · Median der Stufe Umsetzung · 5 Läufe“ (ohne das Etikett vorn). */
export function expectedText(expected: ExpectedCost, stage: string): string {
  const runs: string = expected.runs === 1 ? '1 Lauf' : `${String(expected.runs)} Läufe`;
  return `≈ ${costUsd(expected.medianUsd)} · Median der Stufe ${stage} · ${runs}`;
}

/** „$ 9,41 bisher · 127 Aufrufe · Opus-Anteil 78 %“ in der Kartei-Leiste. */
export function totalText(consumption: ImplementationConsumption): string {
  const opus: string = `${String(Math.round(consumption.opusShare * PERCENT))} %`;
  return `${costUsd(consumption.usd)} bisher · ${callsText(consumption.calls)} · Opus-Anteil ${opus}`;
}
