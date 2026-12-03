import type { CodexModel } from '@/lib/bindings/CodexModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { StationTier } from '@/lib/bindings/StationTier';
import { effortLabel } from '@/lib/labels';
import type { ModelOption } from '@/lib/labels';

const DEFAULT_MODEL_HINT = 'Standard von Codex';

export function recommendedCodexModel(
  models: readonly CodexModel[],
  tier: StationTier | null,
): CodexModel | null {
  if (tier === null) {
    return null;
  }
  return models.find((model: CodexModel) => model.recommendedFor.includes(tier)) ?? null;
}

/** Das Modell, das für `id` gilt: das gewählte, bei `null` das Standardmodell von Codex.
 *  `null`, solange die Liste fehlt oder die Kennung nicht darin steht. */
export function selectedCodexModel(
  models: readonly CodexModel[],
  id: string | null,
): CodexModel | null {
  if (id === null) {
    return models.find((model: CodexModel) => model.isDefault) ?? null;
  }
  return models.find((model: CodexModel) => model.id === id) ?? null;
}

/** Zeilen für das Modellmenü. */
export function codexModelOptions(models: readonly CodexModel[]): ModelOption<string>[] {
  return models.map((model: CodexModel) => ({
    id: model.id,
    name: model.displayName,
    hint: codexModelHint(model),
  }));
}

/** Die Beschreibung von Codex; fehlt sie, steht die Spanne des Denkaufwands da. */
function codexModelHint(model: CodexModel): string {
  if (model.isDefault) {
    return model.description === ''
      ? DEFAULT_MODEL_HINT
      : `${DEFAULT_MODEL_HINT} · ${model.description}`;
  }
  return model.description === '' ? effortRange(model.efforts) : model.description;
}

/** Die Stufen, die das Menü anbietet; ohne Liste alle (`undefined`). */
export function codexEfforts(model: CodexModel | null): readonly Effort[] | undefined {
  return model === null || model.efforts.length === 0 ? undefined : model.efforts;
}

/** Was Codex tatsächlich nimmt: bietet das Modell die Stufe nicht an, seinen Standard. */
export function codexEffort(model: CodexModel | null, effort: Effort): Effort {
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
