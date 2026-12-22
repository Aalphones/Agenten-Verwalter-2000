import {
  codexEffort,
  recommendedCodexModel,
  selectedCodexModel,
} from '@/features/codex/codexModels';
import type { DisplayStatus } from '@/features/sessions/sessionStatus';
import { isLocalMode, isTabAvailable, tabOf } from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { CodexModel } from '@/lib/bindings/CodexModel';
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

/** Der Plan der Station; was er offen lässt, kommt aus `base`: vor dem Start die Session, von der
 *  die Station erbt, danach ihre eigene. */
export function plannedAgent(station: StationView, base: SessionSummary): StationAgent {
  return {
    operatingMode: station.operatingMode ?? base.operatingMode,
    model: station.model ?? base.model,
    codexModel: station.codexModel ?? base.codexModel,
    localModel: station.localModel ?? base.localModel,
    effort: station.effort ?? base.effort,
  };
}

export function planOf(station: StationView): StationPlan {
  const { operatingMode, model, codexModel, localModel, effort } = station;
  return { operatingMode, model, codexModel, localModel, effort };
}

/** Startwerte der ungestarteten Station, einschließlich der Empfehlung für ihre Betriebsart. */
export function startingAgent(
  station: StationView,
  inherited: SessionSummary,
  codexModels: readonly CodexModel[],
): StationAgent {
  const agent: StationAgent = plannedAgent(station, inherited);
  if (station.byUser) {
    return agent;
  }
  if (agent.operatingMode === 'claude') {
    return { ...agent, model: station.model ?? station.recommendedModel ?? inherited.model };
  }
  if (agent.operatingMode === 'codex') {
    return {
      ...agent,
      codexModel:
        station.codexModel ??
        recommendedCodexModel(codexModels, station.tier)?.id ??
        inherited.codexModel,
    };
  }
  return agent;
}

export function hasPlan(station: StationView): boolean {
  return Object.values(planOf(station)).some((value: string | null) => value !== null);
}

/** Der Plan nach einer Wahl im Modellmenü: die Betriebsart und das Modell ihres Reiters; der Rest
 *  bleibt, wie er geplant ist. */
export function planWithChoice(station: StationView, choice: AgentChoice): StationPlan {
  const plan: StationPlan = { ...planOf(station), operatingMode: choice.operatingMode };
  switch (tabOf(choice.operatingMode)) {
    case 'claude':
      return { ...plan, model: choice.model };
    case 'codex':
      return { ...plan, codexModel: choice.codexModel };
    case 'lokal':
      return { ...plan, localModel: choice.localModel };
  }
}

/** Der Denkaufwand, den der Agent nimmt: Codex weicht bei einer Stufe, die das Modell nicht kennt,
 *  auf dessen Standard aus. */
export function effectiveEffort(agent: StationAgent, codexModels: readonly CodexModel[]): Effort {
  if (agent.operatingMode !== 'codex') {
    return agent.effort;
  }
  return codexEffort(selectedCodexModel(codexModels, agent.codexModel), agent.effort);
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
  if (planned === null || station.byUser || !AWAITING_START.includes(station.state)) {
    return null;
  }
  return isTabAvailable(tabOf(planned.operatingMode), availability) ? null : planned.operatingMode;
}

/** Die laufende Session weicht vom Plan der Station ab. Ein leerer Plan-Wert zählt nie, ebenso
 *  wenig das Modell einer Betriebsart, in der die Session nicht läuft; lokal gibt es keinen
 *  Denkaufwand. */
export function deviatesFromPlan(station: StationView, session: SessionSummary | null): boolean {
  if (session === null) {
    return false;
  }
  const planned: StationAgent = plannedAgent(station, session);
  if (planned.operatingMode !== session.operatingMode) {
    return true;
  }
  if (!isLocalMode(session.operatingMode) && planned.effort !== session.effort) {
    return true;
  }
  switch (tabOf(session.operatingMode)) {
    case 'claude':
      return planned.model !== session.model;
    case 'codex':
      return planned.codexModel !== session.codexModel;
    case 'lokal':
      return planned.localModel !== session.localModel;
  }
}
