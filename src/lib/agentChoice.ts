import { selectedCodexModel } from '@/features/codex/codexModels';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { ClaudeModel } from '@/lib/bindings/ClaudeModel';
import type { CodexModel } from '@/lib/bindings/CodexModel';
import type { ModelId } from '@/lib/bindings/ModelId';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionStatus } from '@/lib/bindings/SessionStatus';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { localModelLabel, modelName } from '@/lib/labels';

/** Eine Wahl im Modellmenü (ADR 079). Neben dem Modell der gewählten Betriebsart bleiben die der
 *  anderen stehen, damit ein Wechsel zurück sie wiederfindet. */
export interface AgentChoice {
  operatingMode: OperatingMode;
  model: ModelId;
  /** `null` = Standardmodell von Codex. */
  codexModel: string | null;
  localModel: string | null;
}

/** Reiter des Modellmenüs; „lokal“ fasst beide Betriebsarten mit LM Studio zusammen. */
export type AgentTab = 'claude' | 'codex' | 'lokal';

export type LocalAgentMode = Extract<OperatingMode, 'claudeCodeLocal' | 'standalone'>;

export const NOTE_BEFORE_START =
  'Gilt für den Start dieser Session. Danach ist die Betriebsart fest.';
export const NOTE_AFTER_START =
  'Betriebsart seit dem Start fest. Das Modell gilt ab der nächsten Nachricht.';
export const NOTE_STATION_AFTER_START =
  'Wirkt auf die laufende Session. Betriebsart seit dem Start fest.';
/** Steht dort, wo bei Claude und Codex die Punkte des Denkaufwands stehen. */
export const EFFORT_LOCAL_NOTE = 'entfällt bei lokalen Modellen';

const UNKNOWN_CODEX_DEFAULT = 'Standard';

const ENGINE_LABELS: Record<OperatingMode, string> = {
  claude: 'Claude',
  codex: 'Codex',
  claudeCodeLocal: 'LM Studio',
  standalone: 'Autark',
};

/** In diesen Status arbeitet der Agent: der Core nimmt keinen Wechsel der Betriebsart an. */
const BUSY_STATUSES: readonly SessionStatus[] = ['starting', 'running', 'waiting'];

/** Betriebsarten, deren Modell in LM Studio läuft — ohne Denkaufwand-Stufen. */
export function isLocalMode(mode: OperatingMode): mode is LocalAgentMode {
  return mode === 'claudeCodeLocal' || mode === 'standalone';
}

export function tabOf(mode: OperatingMode): AgentTab {
  if (isLocalMode(mode)) {
    return 'lokal';
  }
  return mode === 'codex' ? 'codex' : 'claude';
}

/** Claude ist immer da; Codex und die lokalen Modelle nur, wenn der Core sie nutzbar meldet. */
export function isTabAvailable(tab: AgentTab, availability: AgentAvailability): boolean {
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
  return mode === 'codex' ? 'Codex fehlt hier' : 'LM Studio läuft nicht';
}

/** Betriebsart und Modell getrennt, weil die Knöpfe sie verschieden einfärben. Fehlt ein
 *  Codex-Modell in `codexModels` (Liste lädt noch), steht seine Kennung da. */
export function choiceParts(
  choice: Readonly<AgentChoice>,
  codexModels: readonly CodexModel[],
  claudeModels: readonly ClaudeModel[] = [],
): { engine: string; model: string } {
  const engine: string = ENGINE_LABELS[choice.operatingMode];
  if (choice.operatingMode === 'claude') {
    return { engine, model: modelName(choice.model, claudeModels) };
  }
  if (choice.operatingMode === 'codex') {
    const known: CodexModel | null = selectedCodexModel(codexModels, choice.codexModel);
    return { engine, model: known?.displayName ?? choice.codexModel ?? UNKNOWN_CODEX_DEFAULT };
  }
  return { engine, model: localModelLabel(choice.localModel) };
}

/** „Claude · Sonnet 5.5“, „Codex · GPT-6-Luna“, „LM Studio · gemma-4-12b-qat“, „Autark · …“. */
export function choiceLabel(
  choice: Readonly<AgentChoice>,
  codexModels: readonly CodexModel[],
  claudeModels: readonly ClaudeModel[] = [],
): string {
  const { engine, model } = choiceParts(choice, codexModels, claudeModels);
  return `${engine} · ${model}`;
}

export function choiceOf(session: Readonly<SessionSummary>): AgentChoice {
  return {
    operatingMode: session.operatingMode,
    model: session.model,
    codexModel: session.codexModel,
    localModel: session.localModel,
  };
}

/** Die Betriebsart, auf die die Session festgelegt ist; `null`, solange sie sich wählen lässt. */
export function lockedModeOf(session: Readonly<SessionSummary>): OperatingMode | null {
  const isFixed: boolean = session.hasAgentHistory || BUSY_STATUSES.includes(session.status);
  return isFixed ? session.operatingMode : null;
}
