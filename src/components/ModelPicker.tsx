import { useState } from 'react';
import type { ReactElement, ReactNode } from 'react';
import { ModelMenuCacheWarning } from '@/components/ModelMenuCacheWarning';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { ModelMenuOptions } from '@/components/ModelMenuOptions';
import { ModelPickerClaudePanel } from '@/components/ModelPickerClaudePanel';
import { ModelPickerLocalPanel } from '@/components/ModelPickerLocalPanel';
import { ModelPickerTabs } from '@/components/ModelPickerTabs';
import type { ModelPickerTab } from '@/components/ModelPickerTabs';
import { Popover } from '@/components/Popover';
import {
  agentModelOptions,
  recommendedAgentModel,
  selectedAgentModel,
} from '@/features/agentmodels/agentModels';
import { useAgentModels } from '@/features/agentmodels/useAgentModels';
import {
  choiceLabel,
  ENGINE_LABELS,
  isTabAvailable,
  isTranslatorMode,
  missingModeLead,
  tabOf,
} from '@/lib/agentChoice';
import type { AgentChoice, AgentTab, LocalAgentMode, TranslatorMode } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { AgentModels } from '@/lib/bindings/AgentModels';
import type { ModelId } from '@/lib/bindings/ModelId';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { StationView } from '@/lib/bindings/StationView';
import './ModelMenu.css';
import './ModelPicker.css';

const MODEL_PICKER_WIDTH = 340;

const TAB_LABELS: Record<AgentTab, string> = {
  claude: 'Claude',
  codex: 'Codex',
  gemini: 'Gemini',
  lokal: 'Lokal',
};
const ALL_TABS: readonly AgentTab[] = ['claude', 'codex', 'gemini', 'lokal'];

/** Wo das Menü steht; danach richtet sich seine Überschrift. */
export type ModelPickerPlace = 'session' | 'new' | 'station' | 'settings';

interface MissingNotice {
  lead: string;
  text: string;
}

interface ModelPickerProps {
  place: ModelPickerPlace;
  value: AgentChoice;
  /** Die festgelegte Betriebsart; `null`, solange sie sich wählen lässt. */
  lockedMode: OperatingMode | null;
  availability: AgentAvailability;
  onChange: (choice: AgentChoice) => void;
  onClose: () => void;
  placement: 'above' | 'below';
  align: 'start' | 'end';
  note: string;
  /** Steht über der Überschrift, durch einen Trenner abgesetzt (Denkaufwand-Punkte). */
  leading?: ReactNode;
  /** Was ein Wechsel am Prompt-Cache kostet; steht im Reiter Claude über der Fußzeile. */
  warning?: ModelMenuWarning | undefined;
  recommendation?: Pick<StationView, 'tier' | 'recommendedModel'> | undefined;
}

/** Das Modellmenü: ein Reiter je Betriebsart, die hier nutzbar ist, darunter deren Modelle
 *  (ADR 079). Gibt es nur Claude, bleibt eine schlichte Modellliste. */
export function ModelPicker({
  place,
  value,
  lockedMode,
  availability,
  onChange,
  onClose,
  placement,
  align,
  note,
  leading,
  warning,
  recommendation,
}: ModelPickerProps): ReactElement {
  const [pickedTab, setPickedTab] = useState<AgentTab | null>(null);
  const tabs: AgentTab[] = ALL_TABS.filter((tab: AgentTab) => isTabAvailable(tab, availability));
  const currentTab: AgentTab = tabOf(value.operatingMode);
  const startTab: AgentTab = tabs.includes(currentTab) ? currentTab : 'claude';
  const shownTab: AgentTab = pickedTab !== null && tabs.includes(pickedTab) ? pickedTab : startTab;
  const lockedTab: AgentTab | null = lockedMode === null ? null : tabOf(lockedMode);
  const hasTabs: boolean = tabs.length > 1;
  // Ohne offenen Übersetzer-Reiter die Liste der Wahl: der Hinweiskasten nennt ihr Modell beim Namen.
  const listedMode: OperatingMode = isTranslatorTab(shownTab) ? shownTab : value.operatingMode;
  const agentModels = useAgentModels(listedMode, isTranslatorMode(listedMode));
  const modelList: AgentModel[] = agentModels.models?.models ?? [];
  const missing: MissingNotice | null = tabs.includes(currentTab)
    ? null
    : missingNotice(value, lockedMode, listedMode === value.operatingMode ? modelList : []);

  function renderTranslatorRows(mode: TranslatorMode): ReactElement {
    if (modelList.length === 0) {
      return <div className="model-menu__empty">{emptyListText(agentModels.models)}</div>;
    }
    const checkedId: string | null =
      value.operatingMode === mode
        ? (selectedAgentModel(modelList, value.agentModel)?.id ?? null)
        : null;
    const recommendedId =
      recommendedAgentModel(modelList, recommendation?.tier ?? null)?.id ?? null;
    const alwaysVisible = new Set(
      modelList
        .filter((model: AgentModel) => model.isDefault || model.recommendedFor.length > 0)
        .map((model: AgentModel) => model.id),
    );
    return (
      <ModelMenuOptions
        options={agentModelOptions(modelList, ENGINE_LABELS[mode])}
        provider={mode}
        alwaysVisible={alwaysVisible}
        selected={checkedId}
        recommended={recommendedId}
        onPick={(id: string): void => {
          onChange({ ...value, operatingMode: mode, agentModel: id });
        }}
      />
    );
  }

  function renderRows(): ReactNode {
    // Die Liste einer anderen Betriebsart wäre nicht wählbar.
    if (lockedTab !== null && lockedTab !== shownTab) {
      return null;
    }
    if (isTranslatorTab(shownTab)) {
      return renderTranslatorRows(shownTab);
    }
    if (shownTab === 'lokal') {
      return (
        <ModelPickerLocalPanel
          value={value}
          lockedMode={lockedMode}
          onPick={(operatingMode: LocalAgentMode, localModel: string): void => {
            onChange({ ...value, operatingMode, agentModel: null, localModel });
          }}
        />
      );
    }
    return (
      <ModelPickerClaudePanel
        selected={value.operatingMode === 'claude' ? value.model : null}
        recommended={recommendation?.recommendedModel ?? null}
        onPick={(model: ModelId): void => {
          onChange({ ...value, operatingMode: 'claude', agentModel: null, model });
        }}
      />
    );
  }

  return (
    <Popover
      label="Modell"
      placement={placement}
      align={align}
      width={MODEL_PICKER_WIDTH}
      className="model-picker"
      onClose={onClose}
    >
      {leading !== undefined && (
        <>
          {leading}
          <div className="model-menu__sep" />
        </>
      )}
      <div className="model-menu__head">{headText(place, lockedMode)}</div>
      {hasTabs && (
        <ModelPickerTabs
          label="Betriebsart"
          variant="tabs"
          tabs={tabs.map((tab: AgentTab): ModelPickerTab<AgentTab> => ({
            id: tab,
            label: TAB_LABELS[tab],
          }))}
          selected={shownTab}
          lockedTo={lockedTab}
          {...(tabs.includes(currentTab) ? { current: currentTab } : {})}
          onSelect={setPickedTab}
          hasInitialFocus={leading === undefined}
        />
      )}
      {missing !== null && (
        <div className="model-picker__missing" role="note">
          <span className="model-picker__missing-icon">
            <WarnMark />
          </span>
          <span>
            <strong>{missing.lead}</strong> {missing.text}
          </span>
        </div>
      )}
      <div className="model-picker__panel" role={hasTabs ? 'tabpanel' : undefined}>
        {renderRows()}
      </div>
      {shownTab === 'claude' && warning !== undefined && (
        <ModelMenuCacheWarning warning={warning} />
      )}
      <div className="model-menu__foot">{note}</div>
    </Popover>
  );
}

function isTranslatorTab(tab: AgentTab): tab is TranslatorMode {
  return tab !== 'lokal' && isTranslatorMode(tab);
}

function headText(place: ModelPickerPlace, lockedMode: OperatingMode | null): string {
  if (place === 'settings') {
    return 'Standardmodell für neue Vorhaben';
  }
  if (place === 'station') {
    return lockedMode === null ? 'Modell der Station (Plan)' : 'Modell dieser Session';
  }
  return 'Modell für diese Session';
}

/** Was zu sagen ist, wenn die gewählte Betriebsart hier fehlt. */
function missingNotice(
  value: AgentChoice,
  lockedMode: OperatingMode | null,
  modelList: readonly AgentModel[],
): MissingNotice {
  const chosen = `Gewählt war ${choiceLabel(value, modelList)}.`;
  const isLocked: boolean = lockedMode !== null;
  const lead = `${missingModeLead(value.operatingMode)}.`;
  if (isTranslatorMode(value.operatingMode)) {
    const advice: string = isLocked
      ? 'Die Betriebsart ist seit dem Start fest.'
      : 'Wähle eine andere Betriebsart.';
    return { lead, text: `${chosen} ${advice}` };
  }
  const advice: string = isLocked
    ? 'Starte LM Studio.'
    : 'Starte LM Studio oder wähle eine andere Betriebsart.';
  return { lead, text: `${chosen} ${advice}` };
}

function emptyListText(models: AgentModels | null): string {
  if (models === null) {
    return 'Modelle werden geladen …';
  }
  return models.error ?? 'Keine Modelle verfügbar.';
}

function WarnMark(): ReactElement {
  return (
    <svg
      width="14"
      height="14"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      aria-hidden="true"
    >
      <path d="M8 2 15 14H1z" />
      <path d="M8 6.5v3.5M8 12v.01" />
    </svg>
  );
}
