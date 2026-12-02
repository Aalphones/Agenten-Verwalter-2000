import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import type { Severity } from '@/lib/severity';

const MEMORY_CHANGED_EVENT = 'memory://changed';

/** Ab diesem Prozentwert der Speicherzusage färbt die Oberfläche den Speicher gelb. */
export const MEMORY_CAUTION_PERCENT = 85;
/** Ab diesem Prozentwert färbt sie ihn rot und zeigt die Warnleiste. */
export const MEMORY_CRITICAL_PERCENT = 92;

/** Schweregrad der Speicherzusage in Prozent: unter 85 unkritisch, ab 85 gelb, ab 92 rot. */
export function memorySeverityOf(percent: number): Severity {
  if (percent >= MEMORY_CRITICAL_PERCENT) {
    return 'critical';
  }
  if (percent >= MEMORY_CAUTION_PERCENT) {
    return 'caution';
  }
  return 'ok';
}

const BYTES_PER_GIGABYTE = 1024 ** 3;
const GIGABYTE_FORMAT = new Intl.NumberFormat('de-DE', { maximumFractionDigits: 1 });

/** Speichergröße in GB mit einer Nachkommastelle, z. B. `11,4 GB`. */
export function formatGigabytes(bytes: number): string {
  return `${GIGABYTE_FORMAT.format(bytes / BYTES_PER_GIGABYTE)} GB`;
}

/** Letzten Speicher-Messwert laden; ohne Windows-Messung gibt es keine Kachel. */
export function loadMemory(): Promise<MemorySnapshot | null> {
  return invoke<MemorySnapshot | null>('memory_load');
}

/** Prozessliste bei geöffnetem Speicherfenster neu laden. */
export function loadMemoryDetails(): Promise<MemoryDetails> {
  return invoke<MemoryDetails>('memory_details');
}

/** Beendet eine verwaiste Agenten-Kommandozeile samt Hilfsprozessen.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `invalid` (keine Waise mehr) */
export async function killOrphan(pid: number, startedAt: number): Promise<void> {
  await invoke('memory_kill_orphan', { pid, startedAt });
}

/** Änderungen am Speicher-Messwert abonnieren. */
export function onMemoryChanged(callback: (snapshot: MemorySnapshot) => void): Promise<UnlistenFn> {
  return listen<MemorySnapshot>(MEMORY_CHANGED_EVENT, (event): void => {
    callback(event.payload);
  });
}
