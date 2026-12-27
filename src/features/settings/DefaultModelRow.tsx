import type { ReactElement } from 'react';
import { SelectButton } from '@/features/settings/SelectButton';
import { SettingRow } from '@/features/settings/SettingRow';
import { LiveModelPicker } from '@/features/sessions/LiveModelPicker';
import { choiceParts, isLocalMode, isTranslatorMode } from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Settings } from '@/lib/bindings/Settings';
import type { SettingsChange } from '@/lib/bindings/SettingsChange';
import { useClaudeModelCatalog } from '@/stores/claudeModels';

const PICKER_NOTE = 'Gilt für neue Vorhaben; weitere Sessions übernehmen den Stand der letzten.';

interface DefaultModelRowProps {
  settings: Settings;
  /** Für den Namen des Agenten-Modells auf dem Knopf. */
  agentModels: readonly AgentModel[];
  isOpen: boolean;
  onToggle: () => void;
  onClose: () => void;
  /** `true`, wenn gespeichert wurde. */
  save: (change: SettingsChange) => Promise<boolean>;
}

/** Betriebsart und Modell, mit denen die erste Session eines neuen Vorhabens startet. */
export function DefaultModelRow({
  settings,
  agentModels,
  isOpen,
  onToggle,
  onClose,
  save,
}: DefaultModelRowProps): ReactElement {
  const choice: AgentChoice = {
    operatingMode: settings.defaultOperatingMode,
    model: settings.defaultModel,
    agentModel: settings.defaultAgentModel,
    localModel: settings.defaultLocalModel,
    cloudChoice: null,
  };
  const claudeModels = useClaudeModelCatalog();
  const { engine, model } = choiceParts(choice, agentModels, claudeModels);

  /** Eine Übersetzer-Betriebsart geht mit ihrem Modell zusammen. Sonst das Modell zuerst: scheitert
   *  es, bleibt die Betriebsart. Die Betriebsart geht auch unverändert mit, sonst überholt eine
   *  noch laufende frühere Wahl die letzte. */
  async function saveChoice(next: AgentChoice): Promise<void> {
    if (isTranslatorMode(next.operatingMode)) {
      await save({
        kind: 'defaultAgent',
        operatingMode: next.operatingMode,
        agentModel: next.agentModel,
      });
      return;
    }
    const modelChange: SettingsChange | null = defaultModelChange(next);
    if (modelChange !== null && !(await save(modelChange))) {
      return;
    }
    await save({ kind: 'defaultOperatingMode', value: next.operatingMode });
  }

  return (
    <SettingRow id="defaultModel">
      <SelectButton
        label="Standardmodell"
        lead={engine}
        value={model}
        isOpen={isOpen}
        onToggle={onToggle}
      >
        <LiveModelPicker
          place="settings"
          value={choice}
          lockedMode={null}
          onChange={(next: AgentChoice): void => {
            saveChoice(next).catch(() => undefined);
          }}
          onClose={onClose}
          placement="below"
          align="end"
          note={PICKER_NOTE}
        />
      </SelectButton>
    </SettingRow>
  );
}

/** Nur für Claude und die lokalen Betriebsarten. */
function defaultModelChange(choice: AgentChoice): SettingsChange | null {
  if (!isLocalMode(choice.operatingMode)) {
    return { kind: 'defaultModel', value: choice.model };
  }
  return choice.localModel === null
    ? null
    : { kind: 'defaultLocalModel', value: choice.localModel };
}
