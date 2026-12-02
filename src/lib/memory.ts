import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';

const MEMORY_CHANGED_EVENT = 'memory://changed';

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
