import { useState } from 'react';
import type { ReactElement, ReactNode } from 'react';
import { ModelMenuCacheWarning } from '@/components/ModelMenuCacheWarning';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { ModelPickerLocalPanel } from '@/components/ModelPickerLocalPanel';
import { ModelPickerTabs } from '@/components/ModelPickerTabs';
import type { ModelPickerTab } from '@/components/ModelPickerTabs';
import { Popover } from '@/components/Popover';
import {
  codexModelOptions,
  recommendedCodexModel,
  selectedCodexModel,
} from '@/features/codex/codexModels';
import { useCodexModels } from '@/features/codex/useCodexModels';
import { choiceLabel, isTabAvailable, missingModeLead, tabOf } from '@/lib/agentChoice';
import type { AgentChoice, AgentTab, LocalAgentMode } from '@/lib/agentChoice';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { CodexModel } from '@/lib/bindings/CodexModel';
import type { CodexModels } from '@/lib/bindings/CodexModels';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { StationView } from '@/lib/bindings/StationView';
import { MODEL_OPTIONS } from '@/lib/labels';
import type { ModelOption } from '@/lib/labels';
import './ModelMenu.css';
import './ModelPicker.css';

const MODEL_PICKER_WIDTH = 340;

const TAB_LABELS: Record<AgentTab, string> = { claude: 'Claude', codex: 'Codex', lokal: 'Lokal' };
const ALL_TABS: readonly AgentTab[] = ['claude', 'codex', 'lokal'];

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
  // Auch ohne offenen Codex-Reiter: der Hinweiskasten nennt das gewählte Modell beim Namen.
  const codex = useCodexModels(shownTab === 'codex' || value.operatingMode === 'codex');
  const codexList: CodexModel[] = codex.models?.models ?? [];
  const missing: MissingNotice | null = tabs.includes(currentTab)
    ? null
    : missingNotice(value, lockedMode, codexList);

  function renderClaudeRows(): ReactElement[] {
    return MODEL_OPTIONS.map((option: ModelOption) => (
      <ModelMenuRow
        key={option.id}
        name={option.name}
        hint={option.hint}
        isRecommended={recommendation?.recommendedModel === option.id}
        isChecked={value.operatingMode === 'claude' && value.model === option.id}
        onPick={(): void => {
          onChange({ ...value, operatingMode: 'claude', model: option.id });
        }}
      />
    ));
  }

  function renderCodexRows(): ReactElement | ReactElement[] {
    if (codexList.length === 0) {
      return <div className="model-menu__empty">{codexEmptyText(codex.models)}</div>;
    }
    const checkedId: string | null =
      value.operatingMode === 'codex'
        ? (selectedCodexModel(codexList, value.codexModel)?.id ?? null)
        : null;
    const recommendedId = recommendedCodexModel(codexList, recommendation?.tier ?? null)?.id;
    return codexModelOptions(codexList).map((option: ModelOption<string>) => (
      <ModelMenuRow
        key={option.id}
        name={option.name}
        hint={option.hint}
        isRecommended={recommendedId === option.id}
        isChecked={option.id === checkedId}
        onPick={(): void => {
          onChange({ ...value, operatingMode: 'codex', codexModel: option.id });
        }}
      />
    ));
  }

  function renderRows(): ReactNode {
    // Die Liste einer anderen Betriebsart wäre nicht wählbar.
    if (lockedTab !== null && lockedTab !== shownTab) {
      return null;
    }
    if (shownTab === 'codex') {
      return renderCodexRows();
    }
    if (shownTab === 'lokal') {
      return (
        <ModelPickerLocalPanel
          value={value}
          lockedMode={lockedMode}
          onPick={(operatingMode: LocalAgentMode, localModel: string): void => {
            onChange({ ...value, operatingMode, localModel });
          }}
        />
      );
    }
    return renderClaudeRows();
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
  codexList: readonly CodexModel[],
): MissingNotice {
  const chosen = `Gewählt war ${choiceLabel(value, codexList)}.`;
  const isLocked: boolean = lockedMode !== null;
  const lead = `${missingModeLead(value.operatingMode)}.`;
  if (value.operatingMode === 'codex') {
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

function codexEmptyText(models: CodexModels | null): string {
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
