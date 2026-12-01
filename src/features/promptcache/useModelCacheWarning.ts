import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { useNow } from '@/features/background/useNow';
import { formatThousands } from '@/features/context/formatTokens';
import { hasPromptCache, promptCacheState } from '@/features/promptcache/promptCacheState';
import type { PromptCacheState } from '@/features/promptcache/promptCacheState';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { modelName } from '@/lib/labels';

/** Die Warnung eines Modellmenüs, solange ein Modellwechsel einen warmen Cache verwirft; sonst
 *  `undefined`. Die Uhr läuft mit, solange der Aufrufer eingehängt ist — der Hook gehört deshalb
 *  ins Menü, damit die Eingabeleiste nicht jede Sekunde mitrendert. */
export function useModelCacheWarning(session: SessionSummary): ModelMenuWarning | undefined {
  const now: number = useNow(true);
  const state: PromptCacheState = promptCacheState(session.promptCache, session.model, now);
  if (!hasPromptCache(session) || state.kind !== 'warm' || session.promptCache === null) {
    return undefined;
  }
  return {
    lead: `Der Cache gilt nur für ${modelName(session.promptCache.model)}`,
    text: `und hält noch ${String(state.minutesLeft)} min. Mit einem anderen Modell schreibt die nächste Nachricht rund ${formatThousands(session.promptCache.tokens)} Token neu.`,
  };
}
