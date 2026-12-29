import { useState } from 'react';
import type { ReactElement } from 'react';
import { EffortDots } from '@/components/EffortDots';
import { agentModelEfforts, selectedAgentModel } from '@/features/agentmodels/agentModels';
import {
  CHIP_EFFORT_TITLE,
  CHIP_LIVE_TITLE,
  CHIP_NOTE_PLAN,
  CHIP_PLAN_SUFFIX,
  CHIP_PLAN_TITLE,
  chipResetLabel,
  chipText,
} from '@/features/implementation/implementationTexts';
import {
  deviatesFromPlan,
  effectiveEffort,
  hasPlan,
  plannedAgent,
  planOf,
  planWithChoice,
  startingAgent,
} from '@/features/implementation/stationState';
import type { StationAgent } from '@/features/implementation/stationState';
import { LiveModelPicker } from '@/features/sessions/LiveModelPicker';
import { SessionModelPicker } from '@/features/sessions/SessionModelPicker';
import {
  choiceOf,
  EFFORT_LOCAL_NOTE,
  isLocalMode,
  isTranslatorMode,
  lockedModeOf,
} from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { StationView } from '@/lib/bindings/StationView';
import type { StationPlan } from '@/lib/implementation';
import { useClaudeModelCatalog } from '@/stores/claudeModels';
import './StationModelChip.css';

type ChipTone = 'plan' | 'ok' | 'warn' | 'neutral';

interface StationModelChipProps {
  station: StationView;
  /** Session der Station; `null` vor dem Start. */
  session: SessionSummary | null;
  /** Von dieser Session erbt eine ungestartete Station, was ihr Plan offen lässt. */
  inherited: SessionSummary | null;
  /** Die geplante Betriebsart ist hier nicht nutzbar. */
  isMissing: boolean;
  providerName: string | undefined;
  /** Modellliste der Übersetzer-Betriebsart für Startvorschau und Denkaufwand. */
  agentModels: readonly AgentModel[];
  onPickPlan: (plan: StationPlan) => void;
  onPickChoice: (choice: AgentChoice, cloudEffort?: Effort) => void;
  onPickEffort: (effort: Effort) => void;
}

/** Betriebsart, Modell und Denkaufwand der Station: vor dem Start der Plan, danach die Session.
 *  Fertige Stationen und deine eigenen zeigen nur. */
export function StationModelChip({
  station,
  session,
  inherited,
  isMissing,
  providerName,
  agentModels,
  onPickPlan,
  onPickChoice,
  onPickEffort,
}: StationModelChipProps): ReactElement | null {
  const [isOpen, setIsOpen] = useState<boolean>(false);
  const claudeModels = useClaudeModelCatalog();
  const isDone: boolean = station.state === 'done';
  const isUnstarted: boolean = station.sessionId === null && !isDone;
  const base: SessionSummary | null = isUnstarted ? inherited : session;

  if (base === null || (station.byUser && !isDone && !hasPlan(station))) {
    return null;
  }

  const agent: StationAgent = isUnstarted
    ? startingAgent(station, base, agentModels)
    : { ...choiceOf(base), effort: base.effort };
  const text: string =
    agent.cloudChoice === null
      ? chipText(agent, agentModels, claudeModels)
      : `${providerName ?? 'Cloud'} · ${agent.cloudChoice.modelId}`;
  const tone: ChipTone = chipTone();
  const className: string =
    tone === 'neutral' ? 'station-chip' : `station-chip station-chip--${tone}`;
  const title: string = isUnstarted ? CHIP_PLAN_TITLE : CHIP_LIVE_TITLE;
  const suffix: ReactElement | null = isUnstarted ? (
    <span className="station-chip__suffix">{CHIP_PLAN_SUFFIX}</span>
  ) : null;

  if (isDone || station.byUser) {
    return (
      <span className={className} title={title}>
        {text}
        {suffix}
      </span>
    );
  }

  function chipTone(): ChipTone {
    if (isDone) {
      return 'neutral';
    }
    if (isUnstarted) {
      return isMissing ? 'warn' : 'plan';
    }
    return deviatesFromPlan(station, session) ? 'warn' : 'ok';
  }

  function close(): void {
    setIsOpen(false);
  }

  function renderEffort(onPick: (effort: Effort) => void): ReactElement {
    const mode: OperatingMode = agent.operatingMode;
    if (isLocalMode(mode)) {
      return (
        <div className="station-chip__effort station-chip__effort--off">
          <span className="station-chip__effort-title">{CHIP_EFFORT_TITLE}</span>
          <span>
            {agent.cloudChoice === null ? EFFORT_LOCAL_NOTE : 'entfällt bei Cloud-Modellen'}
          </span>
        </div>
      );
    }
    const agentModel: AgentModel | null = isTranslatorMode(mode)
      ? selectedAgentModel(agentModels, agent.agentModel)
      : null;
    return (
      <div className="station-chip__effort">
        <EffortDots
          value={effectiveEffort(agent, agentModels)}
          onChange={onPick}
          efforts={agentModelEfforts(agentModel)}
        />
      </div>
    );
  }

  /** Fehlt, wenn die Session dem Plan folgt oder ihre feste Betriebsart eine andere ist. */
  function renderReset(current: SessionSummary): ReactElement | null {
    const planned: StationAgent = plannedAgent(station, current);
    const lockedMode: OperatingMode | null = lockedModeOf(current);
    const isReachable: boolean =
      lockedMode === null ||
      (lockedMode === planned.operatingMode &&
        planned.cloudChoice?.providerId === current.cloudChoice?.providerId);
    if (!isReachable || !deviatesFromPlan(station, current)) {
      return null;
    }
    return (
      <button
        type="button"
        className="station-chip__reset"
        onClick={(): void => {
          onPickChoice(planned);
          if (!isLocalMode(planned.operatingMode) && planned.effort !== current.effort) {
            onPickEffort(planned.effort);
          }
        }}
      >
        {chipResetLabel(planned, agentModels, claudeModels)}
      </button>
    );
  }

  function renderMenu(): ReactElement | null {
    if (!isOpen) {
      return null;
    }
    if (session === null) {
      return (
        <LiveModelPicker
          place="station"
          recommendation={station}
          value={agent}
          lockedMode={null}
          onChange={(choice: AgentChoice, cloudEffort?: Effort): void => {
            const plan = planWithChoice(station, choice);
            onPickPlan(cloudEffort === undefined ? plan : { ...plan, effort: cloudEffort });
          }}
          cloudEffort={agent.effort}
          onClose={close}
          placement="below"
          align="end"
          note={CHIP_NOTE_PLAN}
          leading={renderEffort((effort: Effort): void => {
            onPickPlan({ ...planOf(station), effort });
          })}
        />
      );
    }
    return (
      <SessionModelPicker
        session={session}
        place="station"
        recommendation={station}
        onChange={onPickChoice}
        onClose={close}
        placement="below"
        align="end"
        leading={
          <>
            {renderEffort(onPickEffort)}
            {renderReset(session)}
          </>
        }
      />
    );
  }

  return (
    <div className="station-chip__anchor">
      <button
        type="button"
        className={className}
        title={title}
        aria-haspopup="dialog"
        aria-expanded={isOpen}
        aria-label={`Modell: ${text}${isUnstarted ? ` ${CHIP_PLAN_SUFFIX}` : ''}`}
        onClick={(): void => {
          setIsOpen((wasOpen: boolean) => !wasOpen);
        }}
      >
        {text}
        {suffix}
      </button>
      {renderMenu()}
    </div>
  );
}
