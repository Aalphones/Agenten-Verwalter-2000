import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { StationTier } from '@/lib/bindings/StationTier';
import { effortLabel } from '@/lib/labels';
import type { ModelOption } from '@/lib/labels';

export function recommendedAgentModel(
  models: readonly AgentModel[],
  tier: StationTier | null,
): AgentModel | null {
  if (tier === null) {
    return null;
  }
  return models.find((model: AgentModel) => model.recommendedFor.includes(tier)) ?? null;
}

/** Das Modell, das für `id` gilt: das gewählte, bei `null` das Standardmodell des Agenten.
 *  `null`, solange die Liste fehlt oder die Kennung nicht darin steht. */
export function selectedAgentModel(
  models: readonly AgentModel[],
  id: string | null,
): AgentModel | null {
  if (id === null) {
    return models.find((model: AgentModel) => model.isDefault) ?? null;
  }
  return models.find((model: AgentModel) => model.id === id) ?? null;
}

/** Zeilen für das Modellmenü; `engine` ist der Name der Betriebsart. */
export function agentModelOptions(models: readonly AgentModel[], engine: string): ModelOption[] {
  return models.map((model: AgentModel) => ({
    id: model.id,
    name: model.displayName,
    hint: agentModelHint(model, engine),
  }));
}

/** Die Beschreibung des Agenten; fehlt sie, steht die Spanne des Denkaufwands da. */
function agentModelHint(model: AgentModel, engine: string): string {
  if (model.isDefault) {
    const hint = `Standard von ${engine}`;
    return model.description === '' ? hint : `${hint} · ${model.description}`;
  }
  return model.description === '' ? effortRange(model.efforts) : model.description;
}

/** Die Stufen, die das Menü anbietet; ohne Liste alle (`undefined`). */
export function agentModelEfforts(model: AgentModel | null): readonly Effort[] | undefined {
  return model === null || model.efforts.length === 0 ? undefined : model.efforts;
}

/** Was der Agent tatsächlich nimmt: bietet das Modell die Stufe nicht an, seinen Standard. */
export function agentModelEffort(model: AgentModel | null, effort: Effort): Effort {
  if (model === null || model.efforts.length === 0 || model.efforts.includes(effort)) {
    return effort;
  }
  return model.defaultEffort;
}

function effortRange(efforts: readonly Effort[]): string {
  const first: Effort | undefined = efforts[0];
  const last: Effort | undefined = efforts[efforts.length - 1];
  if (first === undefined || last === undefined) {
    return '';
  }
  if (first === last) {
    return `Denkaufwand ${effortLabel(first)}`;
  }
  return `Denkaufwand ${effortLabel(first)} bis ${effortLabel(last)}`;
}
