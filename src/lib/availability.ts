import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';

const AVAILABILITY_CHANGED_EVENT = 'availability://changed';

/** Welche Betriebsarten gerade wählbar sind. Mit `refresh` fragt der Core LM Studio sofort neu,
 *  sonst höchstens alle 30 s; eine Frage dauert bis zu 3 s. */
export function loadAvailability(refresh: boolean): Promise<AgentAvailability> {
  return invoke<AgentAvailability>('agents_availability', { refresh });
}

/** Meldet, wenn Codex, Gemini oder LM Studio hinzukommt oder wegfällt; danach `loadAvailability` neu laden. */
export function onAvailabilityChanged(callback: () => void): Promise<UnlistenFn> {
  return listen(AVAILABILITY_CHANGED_EVENT, (): void => {
    callback();
  });
}
