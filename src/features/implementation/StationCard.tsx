import type { ReactElement } from 'react';
import { recommendedAgentModel } from '@/features/agentmodels/agentModels';
import { useAgentModels } from '@/features/agentmodels/useAgentModels';
import type { ExpectedCost } from '@/features/implementation/consumptionText';
import type { StationRef } from '@/features/implementation/implementationOrder';
import {
  CANCEL_COUNTDOWN_LABEL,
  CANCEL_COUNTDOWN_TITLE,
  CANCEL_HOLD_TITLE,
  DONE_BY_USER_LABEL,
  DONE_BY_USER_RESULT,
  DONE_BY_USER_TITLE,
  missingModeText,
  OPEN_CHAT_LABEL,
  OPEN_CHAT_TITLE,
  START_NOW_LABEL,
  plannedHint,
  recommendationText,
  recommendationTitle,
  START_NOW_TITLE,
  stateText,
} from '@/features/implementation/implementationTexts';
import { StationCost } from '@/features/implementation/StationCost';
import { StationModelChip } from '@/features/implementation/StationModelChip';
import { useModelProviders } from '@/features/sessions/useModelProviders';
import { StationOrder } from '@/features/implementation/StationOrder';
import { StationQuestion } from '@/features/implementation/StationQuestion';
import { StationReport } from '@/features/implementation/StationReport';
import {
  blockingMode,
  deviatesFromPlan,
  plannedAgent,
  stateTone,
} from '@/features/implementation/stationState';
import type { StationAgent, StationTone } from '@/features/implementation/stationState';
import { useAgentAvailability } from '@/features/sessions/useAgentAvailability';
import { ENGINE_LABELS, isTranslatorMode } from '@/lib/agentChoice';
import type { AgentChoice, TranslatorMode } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Effort } from '@/lib/bindings/Effort';
import { CLOUD_TRANSFER_NOTE } from '@/lib/agentChoice';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { StationConsumption } from '@/lib/bindings/StationConsumption';
import type { StationPlan } from '@/lib/implementation';
import type { StationState } from '@/lib/bindings/StationState';
import { useClaudeModelCatalog } from '@/stores/claudeModels';
import './StationCard.css';

/** In diesen Zuständen startet ▶ die Station sofort, auch an Countdown und Halt (ADR 100) vorbei. */
const START_BUTTON_STATES: readonly StationState[] = [
  'ready',
  'countdown',
  'waitsForMemory',
  'waitsForSlot',
];

interface StationCardProps {
  implementationId: string;
  stationRef: StationRef;
  now: number;
  /** Dateien unter „Alle“ in der Session dieser Station; `null` ohne Session oder Changes. */
  changesCount: number | null;
  /** Session der Station; `null` vor dem Start. */
  session: SessionSummary | null;
  /** Von dieser Session erbt eine ungestartete Station, was ihr Plan offen lässt. */
  inherited: SessionSummary | null;
  /** Verbrauch dieser Station; `null`, solange die Auswertung fehlt. */
  consumption: StationConsumption | null;
  /** Mittlerer Preis der Stufe für eine offene Station. */
  expected: ExpectedCost | null;
  onPickPlan: (stationId: string, plan: StationPlan) => void;
  onPickChoice: (stationId: string, choice: AgentChoice, cloudEffort?: Effort) => void;
  onPickEffort: (stationId: string, effort: Effort) => void;
  onOpenChat: (stationId: string) => void;
  onShowChanges: (stationId: string) => void;
  onStart: (stationId: string) => void;
  onCancelCountdown: (stationId: string) => void;
  onCompleteByUser: (stationId: string, result: string) => void;
}

/** Die große Karte der Station im Fokus; eine offene Rückfrage wird hier beantwortet wie im Chat (ADR 055). */
export function StationCard({
  implementationId,
  stationRef,
  now,
  changesCount,
  session,
  inherited,
  consumption,
  expected,
  onPickPlan,
  onPickChoice,
  onPickEffort,
  onOpenChat,
  onShowChanges,
  onStart,
  onCancelCountdown,
  onCompleteByUser,
}: StationCardProps): ReactElement {
  const { station, phase } = stationRef;
  const number: string = station.sessionNumber === null ? '' : `#${String(station.sessionNumber)}`;
  const base: SessionSummary | null = station.sessionId === null ? inherited : session;
  const planned: StationAgent | null = base === null ? null : plannedAgent(station, base);
  const availability: AgentAvailability = useAgentAvailability(planned?.operatingMode ?? 'claude');
  const translatorMode: TranslatorMode | null = translatorModeOf(planned, session);
  const cloud = session === null ? planned?.cloudChoice : session.cloudChoice;
  const providers = useModelProviders(cloud != null);
  const provider = providers?.find(({ id }) => id === cloud?.providerId);
  const cloudMissing = cloud != null && providers !== null && provider === undefined;
  const hasRecommendation: boolean = !station.byUser && station.tier !== null && cloud == null;
  // Zwei Listen: die Empfehlung nennt Codex und Gemini nebeneinander.
  const codexList: AgentModel[] =
    useAgentModels('codex', translatorMode === 'codex' || (hasRecommendation && availability.codex))
      .models?.models ?? [];
  const geminiList: AgentModel[] =
    useAgentModels(
      'gemini',
      translatorMode === 'gemini' || (hasRecommendation && availability.gemini),
    ).models?.models ?? [];
  const modelList: AgentModel[] = translatorMode === 'gemini' ? geminiList : codexList;
  const claudeModels = useClaudeModelCatalog();
  const missingMode: OperatingMode | null = blockingMode(station, planned, availability);
  const tone: StationTone =
    missingMode === null && !cloudMissing ? stateTone(station.state) : 'wait';

  function renderRecommendation(): ReactElement | null {
    const { tier, recommendedModel } = station;
    if (!hasRecommendation || tier === null || recommendedModel === null) {
      return null;
    }
    const agentRecommendations: AgentModel[] = [
      availability.codex ? recommendedAgentModel(codexList, tier) : null,
      availability.gemini ? recommendedAgentModel(geminiList, tier) : null,
    ].filter((model: AgentModel | null): model is AgentModel => model !== null);
    return (
      <p className="station-card__recommendation" title={recommendationTitle(tier)}>
        {recommendationText(tier, recommendedModel, agentRecommendations, claudeModels)}
      </p>
    );
  }

  function renderState(): ReactElement {
    if (cloudMissing) {
      return (
        <p className="station-card__state station-card__state--warn">
          Der gewählte Cloud-Anbieter wurde entfernt.
        </p>
      );
    }
    if (missingMode !== null) {
      return (
        <p className="station-card__state station-card__state--warn">
          {missingModeText(missingMode)}
        </p>
      );
    }
    return <p className="station-card__state">{stateText(station, now)}</p>;
  }

  function renderPlannedHint(): ReactElement | null {
    if (session === null || !deviatesFromPlan(station, session)) {
      return null;
    }
    return (
      <p className="station-card__planned">
        {plannedHint(plannedAgent(station, session), modelList, claudeModels)}
      </p>
    );
  }

  function renderQuestion(): ReactElement | null {
    if (station.state !== 'asking' || station.openQuestion === null || station.sessionId === null) {
      return null;
    }
    const mode: OperatingMode | null = session?.operatingMode ?? station.operatingMode;
    // Der Schlüssel setzt Sende-Sperre und Tasten je Anfrage neu auf; Entwürfe liegen im Store und bleiben.
    return (
      <StationQuestion
        key={station.openQuestion.requestId}
        sessionId={station.sessionId}
        agentName={mode === null ? 'Der Agent' : ENGINE_LABELS[mode]}
        openQuestion={station.openQuestion}
      />
    );
  }

  function renderChatButton(): ReactElement | null {
    if (station.sessionId === null) {
      return null;
    }
    return (
      <button
        type="button"
        className="station-card__button station-card__button--primary"
        title={OPEN_CHAT_TITLE}
        onClick={(): void => {
          onOpenChat(station.id);
        }}
      >
        {OPEN_CHAT_LABEL}
      </button>
    );
  }

  function renderDoneButton(): ReactElement | null {
    if (!station.byUser || station.state !== 'waitsForYou') {
      return null;
    }
    return (
      <button
        type="button"
        className="station-card__button station-card__button--primary"
        title={DONE_BY_USER_TITLE}
        onClick={(): void => {
          onCompleteByUser(station.id, DONE_BY_USER_RESULT);
        }}
      >
        {DONE_BY_USER_LABEL}
      </button>
    );
  }

  function renderStartButtons(): ReactElement | null {
    if (!START_BUTTON_STATES.includes(station.state)) {
      return null;
    }
    const isHeld: boolean = station.state === 'waitsForMemory' || station.state === 'waitsForSlot';
    return (
      <>
        <button
          type="button"
          className="station-card__button station-card__button--primary"
          title={START_NOW_TITLE}
          disabled={missingMode !== null || cloudMissing}
          onClick={(): void => {
            onStart(station.id);
          }}
        >
          {START_NOW_LABEL}
        </button>
        {(station.state === 'countdown' || isHeld) && (
          <button
            type="button"
            className="station-card__button"
            title={isHeld ? CANCEL_HOLD_TITLE : CANCEL_COUNTDOWN_TITLE}
            onClick={(): void => {
              onCancelCountdown(station.id);
            }}
          >
            {CANCEL_COUNTDOWN_LABEL}
          </button>
        )}
      </>
    );
  }

  function renderChangesButton(): ReactElement | null {
    if (changesCount === null || station.sessionId === null) {
      return null;
    }
    return (
      <button
        type="button"
        className="station-card__button"
        title="Zeigt die geänderten Dateien dieser Session"
        onClick={(): void => {
          onShowChanges(station.id);
        }}
      >
        Changes · {String(changesCount)} Dateien
      </button>
    );
  }

  return (
    <article
      className={`station-card station-card--${tone}`}
      aria-label={`Phase ${phase.key} · ${station.stage}`}
    >
      <div className="station-card__head">
        <b className="station-card__title">
          Phase {phase.key} · {station.stage}
        </b>
        <div className="station-card__head-end">
          <StationModelChip
            key={station.id}
            station={station}
            session={session}
            inherited={inherited}
            isMissing={missingMode !== null || cloudMissing}
            providerName={provider?.name}
            agentModels={modelList}
            onPickPlan={(plan: StationPlan): void => {
              onPickPlan(station.id, plan);
            }}
            onPickChoice={(choice: AgentChoice, cloudEffort?: Effort): void => {
              onPickChoice(station.id, choice, cloudEffort);
            }}
            onPickEffort={(effort: Effort): void => {
              onPickEffort(station.id, effort);
            }}
          />
          <span className="station-card__number">{number}</span>
        </div>
      </div>
      {session === null && cloud != null && !cloudMissing && (
        <p className="station-card__state" title={CLOUD_TRANSFER_NOTE}>
          {station.cloudChoice === null ? 'Geerbtes Cloud-Ziel. ' : ''}
          {CLOUD_TRANSFER_NOTE}
        </p>
      )}
      <p className="station-card__phase">{phase.title}</p>
      {renderRecommendation()}
      <div className="station-card__status">
        {renderState()}
        {renderPlannedHint()}
      </div>
      {renderQuestion()}
      <StationOrder
        key={`order:${station.id}`}
        implementationId={implementationId}
        phase={phase}
        station={station}
      />
      <StationReport
        key={`report:${station.id}`}
        implementationId={implementationId}
        station={station}
      />
      <StationCost stage={station.stage} consumption={consumption} expected={expected} />
      <div className="station-card__actions">
        {renderChatButton()}
        {renderStartButtons()}
        {renderDoneButton()}
        {renderChangesButton()}
      </div>
    </article>
  );
}

/** Deren Modellliste die Karte braucht: die der geplanten Betriebsart, sonst die der Session. */
function translatorModeOf(
  planned: StationAgent | null,
  session: SessionSummary | null,
): TranslatorMode | null {
  if (planned !== null && isTranslatorMode(planned.operatingMode)) {
    return planned.operatingMode;
  }
  return session !== null && isTranslatorMode(session.operatingMode) ? session.operatingMode : null;
}
