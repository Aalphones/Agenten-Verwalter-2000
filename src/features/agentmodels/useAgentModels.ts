import { useEffect, useState } from 'react';
import { isTranslatorMode } from '@/lib/agentChoice';
import type { TranslatorMode } from '@/lib/agentChoice';
import type { AgentModels } from '@/lib/bindings/AgentModels';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import { loadAgentModels } from '@/lib/agentModels';
import { commandErrorText } from '@/lib/errors';

interface LoadResult {
  /** Welcher Abruf diese Antwort geliefert hat. */
  attempt: number;
  mode: TranslatorMode;
  models: AgentModels;
}

interface AgentModelsState {
  models: AgentModels | null;
  isLoading: boolean;
  reload: () => void;
}

/** Die Modelle der Übersetzer-Betriebsart `mode`: geladen, jedes Mal wenn sie wechselt oder
 *  `isEnabled` auf `true` geht, und bei `reload()`. Sonst, und in jeder anderen Betriebsart, wird
 *  kein Agent gestartet. */
export function useAgentModels(mode: OperatingMode, isEnabled: boolean): AgentModelsState {
  const [attempt, setAttempt] = useState<number>(0);
  const [result, setResult] = useState<LoadResult | null>(null);
  const wanted: TranslatorMode | null = isEnabled && isTranslatorMode(mode) ? mode : null;

  useEffect(() => {
    if (wanted === null) {
      return undefined;
    }
    const requested: TranslatorMode = wanted;
    // Nur die jüngste Antwort zählt: ein Wechsel der Betriebsart überholt einen langsamen Abruf.
    let isCurrent = true;
    function finish(models: AgentModels): void {
      if (isCurrent) {
        setResult({ attempt, mode: requested, models });
      }
    }
    loadAgentModels(requested)
      .then(finish)
      .catch((reason: unknown) => {
        finish({ models: [], error: commandErrorText(reason) });
      });
    return (): void => {
      isCurrent = false;
    };
  }, [wanted, attempt]);

  function reload(): void {
    setAttempt((current: number) => current + 1);
  }

  // Die Liste einer anderen Betriebsart gilt hier nicht: ihre Kennungen kennt der Agent nicht.
  const current: LoadResult | null = result !== null && result.mode === mode ? result : null;
  return {
    models: current?.models ?? null,
    isLoading: wanted !== null && current?.attempt !== attempt,
    reload,
  };
}
