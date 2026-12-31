import { selectedAgentModel } from '@/features/agentmodels/agentModels';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import type { ClaudeModel } from '@/lib/bindings/ClaudeModel';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { CloudChoice } from '@/lib/bindings/CloudChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { ModelId } from '@/lib/bindings/ModelId';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionStatus } from '@/lib/bindings/SessionStatus';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { localModelLabel, modelName } from '@/lib/labels';

/** Eine Wahl im Modellmenü (ADR 079). Claude- und LM-Studio-Modell bleiben bei einem Wechsel der
 *  Betriebsart stehen, damit ein Wechsel zurück sie wiederfindet; das Agenten-Modell gilt nur für
 *  die Betriebsart daneben (ADR 103). */
export interface AgentChoice {
  operatingMode: OperatingMode;
  model: ModelId;
  /** Modell einer Übersetzer-Betriebsart; `null` = deren Standardmodell. */
  agentModel: string | null;
  localModel: string | null;
  cloudChoice: CloudChoice | null;
}

/** Betriebsarten, vor deren Agent ein Übersetzer in `verwalter.exe` steht (ADR 031, ADR 103). */
export type TranslatorMode = Extract<OperatingMode, 'codex' | 'gemini'>;

/** Reiter des Modellmenüs; „lokal“ fasst beide Betriebsarten mit LM Studio zusammen. */
export type AgentTab = 'claude' | TranslatorMode | 'lokal' | 'cloud';

export type LocalAgentMode = Extract<OperatingMode, 'claudeCodeLocal' | 'standalone'>;

export const NOTE_BEFORE_START =
  'Gilt für den Start dieser Session. Danach sind Betriebsart und Cloud-Anbieter fest.';
export const NOTE_AFTER_START =
  'Betriebsart und Cloud-Anbieter sind seit dem Start fest. Das Modell gilt ab der nächsten Nachricht.';
export const NOTE_STATION_AFTER_START =
  'Das Modell gilt ab der nächsten Nachricht. Betriebsart und Cloud-Anbieter sind fest.';
/** Steht dort, wo bei den anderen Betriebsarten die Punkte des Denkaufwands stehen. */
export const EFFORT_LOCAL_NOTE = 'entfällt bei lokalen Modellen';

const UNKNOWN_DEFAULT_MODEL = 'Standard';

export const ENGINE_LABELS: Record<OperatingMode, string> = {
  claude: 'Claude',
  codex: 'Codex',
  gemini: 'Gemini',
  claudeCodeLocal: 'LM Studio',
  standalone: 'Autark',
};

/** In diesen Status arbeitet der Agent: der Core nimmt keinen Wechsel der Betriebsart an. */
const BUSY_STATUSES: readonly SessionStatus[] = ['starting', 'running', 'waiting'];

/** Betriebsarten, die ohne Cloud-Wahl in LM Studio laufen. */
export function isLocalMode(mode: OperatingMode): mode is LocalAgentMode {
  return mode === 'claudeCodeLocal' || mode === 'standalone';
}

export function hasEffort(mode: OperatingMode, cloudChoice: CloudChoice | null): boolean {
  return !isLocalMode(mode) || cloudChoice !== null;
}

/** Behält die gewählte Stufe, sonst gilt die Vorgabe des Modells oder seine höchste Stufe. */
export function cloudEffort(model: CatalogModel | undefined, current: Effort): Effort {
  const efforts = model?.reasoningEfforts;
  if (efforts === undefined || efforts.includes(current)) return current;
  const preferred = model?.defaultReasoningEffort;
  if (preferred !== undefined && efforts.includes(preferred)) return preferred;
  return efforts[efforts.length - 1] ?? current;
}

/** Entspricht `OperatingMode::translator` im Core. */
export function isTranslatorMode(mode: OperatingMode): mode is TranslatorMode {
  return mode === 'codex' || mode === 'gemini';
}

export function tabOf(mode: OperatingMode, cloudChoice: CloudChoice | null = null): AgentTab {
  if (cloudChoice !== null) return 'cloud';
  return isLocalMode(mode) ? 'lokal' : mode;
}

/** Claude ist immer da; Codex, Gemini und die lokalen Modelle nur, wenn der Core sie nutzbar meldet. */
export function isTabAvailable(tab: AgentTab, availability: AgentAvailability): boolean {
  if (tab === 'gemini') {
    return availability.gemini;
  }
  if (tab === 'codex') {
    return availability.codex;
  }
  if (tab === 'lokal') {
    return availability.local;
  }
  return true;
}

/** Was fehlt, wenn die Betriebsart `mode` hier nicht nutzbar ist — ohne Satzzeichen. */
export function missingModeLead(mode: OperatingMode): string {
  return isTranslatorMode(mode) ? `${ENGINE_LABELS[mode]} fehlt hier` : 'LM Studio läuft nicht';
}

/** Betriebsart und Modell getrennt, weil die Knöpfe sie verschieden einfärben. Fehlt ein
 *  Agenten-Modell in `agentModels` (Liste lädt noch) oder ein Cloud-Modell im Katalog, steht seine
 *  Kennung da. */
export function choiceParts(
  choice: Readonly<AgentChoice>,
  agentModels: readonly AgentModel[],
  claudeModels: readonly ClaudeModel[] = [],
  cloudModelName?: string,
): { engine: string; model: string } {
  if (choice.cloudChoice !== null) {
    return {
      engine: ENGINE_LABELS.standalone,
      model: cloudModelName ?? choice.cloudChoice.modelId,
    };
  }
  const engine: string = ENGINE_LABELS[choice.operatingMode];
  if (choice.operatingMode === 'claude') {
    return { engine, model: modelName(choice.model, claudeModels) };
  }
  if (isTranslatorMode(choice.operatingMode)) {
    const known: AgentModel | null = selectedAgentModel(agentModels, choice.agentModel);
    return { engine, model: known?.displayName ?? choice.agentModel ?? UNKNOWN_DEFAULT_MODEL };
  }
  return { engine, model: localModelLabel(choice.localModel) };
}

/** „Claude · Sonnet 5.5“, „Codex · GPT-6-Luna“, „LM Studio · gemma-4-12b-qat“, „Autark · …“. */
export function choiceLabel(
  choice: Readonly<AgentChoice>,
  agentModels: readonly AgentModel[],
  claudeModels: readonly ClaudeModel[] = [],
  cloudModelName?: string,
): string {
  const { engine, model } = choiceParts(choice, agentModels, claudeModels, cloudModelName);
  return `${engine} · ${model}`;
}

export function choiceOf(session: Readonly<SessionSummary>): AgentChoice {
  return {
    operatingMode: session.operatingMode,
    model: session.model,
    agentModel: session.agentModel,
    localModel: session.localModel,
    cloudChoice: session.cloudChoice,
  };
}

/** Die Betriebsart, auf die die Session festgelegt ist; `null`, solange sie sich wählen lässt. */
export function lockedModeOf(session: Readonly<SessionSummary>): OperatingMode | null {
  const isFixed: boolean =
    session.targetLocked || session.hasAgentHistory || BUSY_STATUSES.includes(session.status);
  return isFixed ? session.operatingMode : null;
}
