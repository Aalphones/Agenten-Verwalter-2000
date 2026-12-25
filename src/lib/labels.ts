import type { ClaudeModel } from '@/lib/bindings/ClaudeModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { Mode } from '@/lib/bindings/Mode';
import type { ModelId } from '@/lib/bindings/ModelId';

const NO_LOCAL_MODEL_LABEL = 'Kein Modell gewählt';

export interface ModelOption {
  readonly id: ModelId;
  readonly name: string;
  readonly hint: string;
}

export interface ModeOption {
  readonly id: Mode;
  readonly icon: string;
  readonly label: string;
  readonly hint: string;
}

export interface EffortOption {
  readonly id: Effort;
  readonly label: string;
}

/** Text zu `CommandError` `codexNotFound` — die Variante trägt keine eigene Meldung. */
export const CODEX_NOT_FOUND_MESSAGE =
  'Codex nicht gefunden — installiere die Codex-Erweiterung für VS Code oder setze VERWALTER_CODEX_PATH.';

export const GEMINI_NOT_FOUND_MESSAGE =
  'Gemini nicht gefunden — installiere die Antigravity CLI (agy) oder setze VERWALTER_GEMINI_PATH.';

export const MODEL_OPTIONS: readonly ModelOption[] = [
  { id: 'fable', name: 'Fable 5.2', hint: 'Am stärksten, für Planung und Architektur' },
  { id: 'opus', name: 'Opus 5.6', hint: 'Gründlich, für schwierige Umsetzung' },
  { id: 'opusplan', name: 'Opus Plan', hint: 'Opus plant, Sonnet setzt um' },
  { id: 'sonnet', name: 'Sonnet 5.6', hint: 'Schnell und ausgewogen' },
  { id: 'haiku', name: 'Haiku 5.5', hint: 'Am schnellsten, für Kleinkram' },
] as const;

export const MODE_OPTIONS: readonly ModeOption[] = [
  {
    id: 'manual',
    icon: '✋',
    label: 'Manuell',
    hint: 'Der Agent fragt vor jeder Änderung um Erlaubnis',
  },
  {
    id: 'edit',
    icon: '</>',
    label: 'Automatisch bearbeiten',
    hint: 'Der Agent ändert Dateien ohne Rückfrage, fragt aber vor Befehlen',
  },
  {
    id: 'plan',
    icon: '☰',
    label: 'Planen',
    hint: 'Der Agent untersucht den Code und legt einen Plan vor, bevor er etwas ändert',
  },
  {
    id: 'auto',
    icon: 'ϟ',
    label: 'Auto',
    hint: 'Der Agent führt aus, was eine Sicherheitsprüfung besteht, und hält bei Riskantem an',
  },
] as const;

export const EFFORT_OPTIONS: readonly EffortOption[] = [
  { id: 'low', label: 'Niedrig' },
  { id: 'medium', label: 'Mittel' },
  { id: 'high', label: 'Hoch' },
  { id: 'xhigh', label: 'Sehr hoch' },
  { id: 'max', label: 'Max' },
] as const;

export function modelName(id: ModelId, catalog: readonly ClaudeModel[] = []): string {
  const confirmed = catalog.find((model: ClaudeModel): boolean => model.value === id);
  if (confirmed !== undefined) {
    return confirmed.displayName;
  }
  const option: ModelOption | undefined = MODEL_OPTIONS.find(
    (candidate: ModelOption) => candidate.id === id,
  );
  return option === undefined ? id : option.name;
}

/** Der Teil der LM-Studio-Kennung nach dem letzten `/`; `null` heißt: kein Modell gewählt. */
export function localModelLabel(id: string | null): string {
  if (id === null) {
    return NO_LOCAL_MODEL_LABEL;
  }
  return id.slice(id.lastIndexOf('/') + 1);
}

export function effortLabel(id: Effort): string {
  const option: EffortOption | undefined = EFFORT_OPTIONS.find(
    (candidate: EffortOption) => candidate.id === id,
  );
  return option === undefined ? id : option.label;
}

/** Codex-Abos, die sich nicht durch Großschreibung des ersten Buchstabens lesen lassen. */
const PLAN_LABEL: Readonly<Record<string, string>> = {
  prolite: 'Pro Lite',
  promax: 'Pro Max',
  edu_plus: 'Edu Plus',
  edu_pro: 'Edu Pro',
};

/** Abo-Name aus der Kommandozeile (`pro`) für die Anzeige (`Pro`); Unbekanntes bleibt lesbar. */
export function planLabel(plan: string): string {
  return PLAN_LABEL[plan] ?? plan.charAt(0).toUpperCase() + plan.slice(1);
}

export function repositoryCountLabel(count: number): string {
  if (count === 0) {
    return 'Kein Repository';
  }
  if (count === 1) {
    return '1 Repository';
  }
  return `${String(count)} Repositories`;
}

export function modeOption(id: Mode): ModeOption {
  const option: ModeOption | undefined = MODE_OPTIONS.find(
    (candidate: ModeOption) => candidate.id === id,
  );
  if (option === undefined) {
    throw new Error(`Unbekannter Modus: ${id}`);
  }
  return option;
}
