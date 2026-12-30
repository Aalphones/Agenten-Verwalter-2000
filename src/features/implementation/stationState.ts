import {
  agentModelEffort,
  recommendedAgentModel,
  selectedAgentModel,
} from '@/features/agentmodels/agentModels';
import type { DisplayStatus } from '@/features/sessions/sessionStatus';
import { hasEffort, isLocalMode, isTabAvailable, isTranslatorMode, tabOf } from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { StationState } from '@/lib/bindings/StationState';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { StationView } from '@/lib/bindings/StationView';
import type { StationPlan } from '@/lib/implementation';

/** Womit eine Station läuft: Betriebsart, Modelle und Denkaufwand. */
export type StationAgent = AgentChoice & { effort: Effort };

const LABEL: Record<StationState, string> = {
  pending: 'wartet',
  ready: 'bereit',
  countdown: 'startet gleich',
  waitsForMemory: 'wartet auf Speicher',
  waitsForSlot: 'wartet auf Platz',
  starting: 'startet',
  running: 'läuft',
  waitsForScript: 'wartet auf Skript',
  waitsForLimit: 'wartet aufs Kontingent',
  asking: 'fragt dich',
  waitsForYou: 'wartet auf dich',
  done: 'fertig',
  error: 'Fehler',
};

/** Symbol der Sessions, damit Umsetzung und Session-Zeilen gleich aussehen. */
const ICON: Record<StationState, DisplayStatus> = {
  pending: 'new',
  ready: 'new',
  countdown: 'handoff',
  waitsForMemory: 'script',
  waitsForSlot: 'script',
  starting: 'starting',
  running: 'running',
  waitsForScript: 'script',
  waitsForLimit: 'script',
  asking: 'waiting',
  waitsForYou: 'waiting',
  done: 'completed',
  error: 'error',
};

/** Farbfamilie eines Zustands für Punkt, Linie und Kartenrand. */
export type StationTone = 'done' | 'run' | 'wait' | 'error' | 'todo';

const TONE: Record<StationState, StationTone> = {
  pending: 'todo',
  ready: 'todo',
  countdown: 'todo',
  waitsForMemory: 'todo',
  waitsForSlot: 'todo',
  starting: 'run',
  running: 'run',
  waitsForScript: 'run',
  waitsForLimit: 'run',
  asking: 'wait',
  waitsForYou: 'wait',
  done: 'done',
  error: 'error',
};

/** Rang für die Fokus-Automatik; kleiner = dringender (wie `urgency` im Core). */
const URGENCY_RANK: Record<StationState, number> = {
  asking: 0,
  waitsForYou: 1,
  error: 2,
  countdown: 3,
  running: 4,
  starting: 4,
  waitsForScript: 4,
  waitsForLimit: 4,
  waitsForMemory: 4,
  waitsForSlot: 4,
  ready: 5,
  pending: 6,
  done: 7,
};

export function stateTone(state: StationState): StationTone {
  return TONE[state];
}

export function urgencyRank(state: StationState): number {
  return URGENCY_RANK[state];
}

export function stateLabel(state: StationState): string {
  return LABEL[state];
}

export function stateIcon(state: StationState): DisplayStatus {
  return ICON[state];
}

/** Wie im Core: eine ungestartete Station erbt von der jüngsten Nicht-Stations-Session des
 *  Vorhabens, damit eine umgestellte Station nicht auf nachfolgende durchschlägt; gibt es keine,
 *  gilt die mit der höchsten Nummer. */
export function stationInheritanceSource(
  projectSessions: readonly SessionSummary[],
): SessionSummary | null {
  for (let index = projectSessions.length - 1; index >= 0; index -= 1) {
    const candidate: SessionSummary | undefined = projectSessions[index];
    if (candidate !== undefined && candidate.stationOf === null) {
      return candidate;
    }
  }
  return projectSessions[projectSessions.length - 1] ?? null;
}

/** Der Plan der Station; was er offen lässt, kommt aus `base`: vor dem Start die Session, von der
 *  die Station erbt, danach ihre eigene. */
export function plannedAgent(station: StationView, base: SessionSummary): StationAgent {
  const operatingMode: OperatingMode = station.operatingMode ?? base.operatingMode;
  const inheritsTarget = station.operatingMode === null && station.localModel === null;
  const cloudChoice = station.cloudChoice ?? (inheritsTarget ? base.cloudChoice : null);
  return {
    operatingMode,
    model: station.model ?? base.model,
    agentModel: isTranslatorMode(operatingMode)
      ? (station.agentModel ?? inheritedAgentModel(operatingMode, base))
      : null,
    localModel: cloudChoice === null ? (station.localModel ?? base.localModel) : null,
    cloudChoice,
    effort: station.effort ?? base.effort,
  };
}

/** Wie `planned_agent_model` im Core: nur eine Session derselben Betriebsart vererbt ihr
 *  Agenten-Modell, eine andere kennt dessen Kennung nicht (ADR 103). */
function inheritedAgentModel(operatingMode: OperatingMode, base: SessionSummary): string | null {
  return base.operatingMode === operatingMode ? base.agentModel : null;
}

export function planOf(station: StationView): StationPlan {
  const { operatingMode, model, agentModel, localModel, cloudChoice, effort } = station;
  return { operatingMode, model, agentModel, localModel, cloudChoice, effort };
}

/** Startwerte der ungestarteten Station, einschließlich der Empfehlung für ihre Betriebsart. */
export function startingAgent(
  station: StationView,
  inherited: SessionSummary,
  agentModels: readonly AgentModel[],
): StationAgent {
  const agent: StationAgent = plannedAgent(station, inherited);
  if (station.byUser) {
    return agent;
  }
  if (agent.operatingMode === 'claude') {
    return { ...agent, model: station.model ?? station.recommendedModel ?? inherited.model };
  }
  if (isTranslatorMode(agent.operatingMode)) {
    return {
      ...agent,
      effort:
        // Wie `apply_plan` im Core: unter Gemini trägt die Stufe auch den Denkaufwand.
        station.effort ??
        (agent.operatingMode === 'gemini' ? station.recommendedGeminiEffort : null) ??
        agent.effort,
      agentModel:
        station.agentModel ??
        recommendedAgentModel(agentModels, station.tier)?.id ??
        agent.agentModel,
    };
  }
  return agent;
}

export function hasPlan(station: StationView): boolean {
  return Object.values(planOf(station)).some((value: unknown) => value !== null);
}

/** Der Plan nach einer Wahl im Modellmenü: die Betriebsart und das Modell ihres Reiters; der Rest
 *  bleibt, wie er geplant ist, bis auf ein Agenten-Modell, das nur in seiner Betriebsart gilt. */
export function planWithChoice(station: StationView, choice: AgentChoice): StationPlan {
  const plan: StationPlan = {
    ...planOf(station),
    operatingMode: choice.operatingMode,
    agentModel: isTranslatorMode(choice.operatingMode) ? choice.agentModel : null,
    cloudChoice: choice.cloudChoice,
  };
  if (choice.cloudChoice !== null) return { ...plan, model: null, localModel: null };
  if (isTranslatorMode(choice.operatingMode)) {
    return plan;
  }
  return isLocalMode(choice.operatingMode)
    ? { ...plan, localModel: choice.localModel }
    : { ...plan, model: choice.model };
}

/** Der Denkaufwand, den der Agent nimmt: die Übersetzer-Betriebsarten weichen bei einer Stufe, die
 *  das Modell nicht kennt, auf dessen Standard aus. */
export function effectiveEffort(agent: StationAgent, agentModels: readonly AgentModel[]): Effort {
  if (!isTranslatorMode(agent.operatingMode)) {
    return agent.effort;
  }
  return agentModelEffort(selectedAgentModel(agentModels, agent.agentModel), agent.effort);
}

/** In diesen Zuständen steht der Start noch aus. */
const AWAITING_START: readonly StationState[] = [
  'pending',
  'ready',
  'countdown',
  'waitsForMemory',
  'waitsForSlot',
];

/** Die geplante Betriebsart, die den Start verhindert, weil sie hier nicht nutzbar ist; sonst
 *  `null`. Der Core meldet das nicht selbst: ein gescheiterter Auto-Start lässt die Station
 *  „bereit“. */
export function blockingMode(
  station: StationView,
  planned: StationAgent | null,
  availability: AgentAvailability,
): OperatingMode | null {
  if (
    planned === null ||
    planned.cloudChoice !== null ||
    station.byUser ||
    !AWAITING_START.includes(station.state)
  ) {
    return null;
  }
  return isTabAvailable(tabOf(planned.operatingMode), availability) ? null : planned.operatingMode;
}

/** Die laufende Session weicht vom Plan der Station ab. Ein leerer Plan-Wert zählt nie, ebenso
 *  wenig das Modell einer Betriebsart, in der die Session nicht läuft; LM Studio hat keinen
 *  Denkaufwand. */
export function deviatesFromPlan(station: StationView, session: SessionSummary | null): boolean {
  if (session === null) {
    return false;
  }
  const planned: StationAgent = plannedAgent(station, session);
  if (planned.operatingMode !== session.operatingMode) {
    return true;
  }
  if (hasEffort(session.operatingMode, session.cloudChoice) && planned.effort !== session.effort) {
    return true;
  }
  if (planned.cloudChoice !== null || session.cloudChoice !== null) {
    return (
      planned.cloudChoice?.providerId !== session.cloudChoice?.providerId ||
      planned.cloudChoice?.modelId !== session.cloudChoice?.modelId
    );
  }
  if (isTranslatorMode(session.operatingMode)) {
    return planned.agentModel !== session.agentModel;
  }
  return isLocalMode(session.operatingMode)
    ? planned.localModel !== session.localModel
    : planned.model !== session.model;
}
