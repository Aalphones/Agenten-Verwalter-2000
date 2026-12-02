import { invoke } from '@tauri-apps/api/core';
import { listen, type Event, type UnlistenFn } from '@tauri-apps/api/event';
import type { BackfillState } from '@/lib/bindings/BackfillState';
import type { CompareFilter } from '@/lib/bindings/CompareFilter';
import type { CompareView } from '@/lib/bindings/CompareView';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { ImplementationConsumption } from '@/lib/bindings/ImplementationConsumption';
import type { SessionOverview } from '@/lib/bindings/SessionOverview';

const CONSUMPTION_BACKFILL_EVENT = 'consumption://backfill';

/** Rechnet den Verbrauchsbeleg einer Session aus ihrem Claude-Transkript. */
export function loadSessionConsumption(sessionId: string): Promise<ConsumptionReceipt> {
  return invoke<ConsumptionReceipt>('consumption_session', { sessionId });
}

/** Rechnet den Verbrauchsbeleg der Stationen einer Umsetzung. */
export function loadImplementationConsumption(
  implementationId: string,
): Promise<ImplementationConsumption> {
  return invoke<ImplementationConsumption>('consumption_implementation', { implementationId });
}

/** Kosten, Tempo und Kontingent-Anteil je Session samt beendeten Sessions und Prognose. */
export function loadSessionOverview(): Promise<SessionOverview> {
  return invoke<SessionOverview>('session_overview');
}

/** Lädt Kennzahlen, Wochenreihen, Marken und Skill-Größen für den gewählten Filter. */
export function loadConsumptionCompare(filter: CompareFilter): Promise<CompareView> {
  return invoke<CompareView>('consumption_compare', { filter });
}

/** Startet das Nachrechnen aller Claude-Verläufe; Fortschritt kommt als Ereignis. */
export function startConsumptionBackfill(): Promise<void> {
  return invoke('consumption_backfill');
}

/** Setzt eine Verbrauchsmarke für ein ISO-Datum und liefert ihre ID. */
export function addConsumptionMark(date: string, label: string): Promise<number> {
  return invoke<number>('consumption_mark_add', { date, label });
}

/** Entfernt eine Verbrauchsmarke anhand ihrer ID. */
export function removeConsumptionMark(id: number): Promise<void> {
  return invoke('consumption_mark_remove', { id });
}

/** Empfängt Fortschritt und Abschluss des Nachrechnens. */
export function onConsumptionBackfill(
  callback: (state: BackfillState) => void,
): Promise<UnlistenFn> {
  return listen<BackfillState>(CONSUMPTION_BACKFILL_EVENT, (event: Event<BackfillState>) => {
    callback(event.payload);
  });
}
