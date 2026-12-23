import { invoke } from '@tauri-apps/api/core';
import type { TranslatorMode } from '@/lib/agentChoice';
import type { AgentModels } from '@/lib/bindings/AgentModels';

/** Die Modelle, die der Agent der Betriebsart anbietet (der Core speichert sie zehn Minuten
 *  zwischen); ein Fehler steht in `error`, kein Throw. */
export function loadAgentModels(operatingMode: TranslatorMode): Promise<AgentModels> {
  return invoke<AgentModels>('agent_models', { operatingMode });
}
