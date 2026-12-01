import { useState } from 'react';
import type { ReactElement } from 'react';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { ModelPickerTabs } from '@/components/ModelPickerTabs';
import type { ModelPickerTab } from '@/components/ModelPickerTabs';
import { localModelHint } from '@/features/settings/localModelHint';
import { useLocalModels } from '@/features/settings/useLocalModels';
import { isLocalMode } from '@/lib/agentChoice';
import type { AgentChoice, LocalAgentMode } from '@/lib/agentChoice';
import type { LocalModel } from '@/lib/bindings/LocalModel';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import './ModelPicker.css';

const NOT_LOADED_HINT = 'Nicht geladen';

const AGENT_TABS: readonly ModelPickerTab<LocalAgentMode>[] = [
  {
    id: 'claudeCodeLocal',
    label: 'Claude Code + LM Studio',
    info: 'Claude Code + LM Studio: dieselbe Claude-Kommandozeile mit Werkzeugen, Skills, Hooks und Anweisungen; das Modell läuft in LM Studio.',
  },
  {
    id: 'standalone',
    label: 'Autark',
    info: 'Autark: eigener, kleinerer Agent des Verwalters mit dem lokalen Modell, ohne Claude-Kommandozeile und ohne Anthropic.',
  },
];

interface ModelPickerLocalPanelProps {
  value: AgentChoice;
  lockedMode: OperatingMode | null;
  onPick: (operatingMode: LocalAgentMode, localModel: string) => void;
}

/** Der Reiter „Lokal“: wer arbeitet (Claude Code oder der autarke Agent) und mit welchem Modell
 *  aus LM Studio. */
export function ModelPickerLocalPanel({
  value,
  lockedMode,
  onPick,
}: ModelPickerLocalPanelProps): ReactElement {
  const { models, isLoading } = useLocalModels(true);
  const [pickedAgent, setPickedAgent] = useState<LocalAgentMode | null>(null);
  const lockedAgent: LocalAgentMode | null =
    lockedMode !== null && isLocalMode(lockedMode) ? lockedMode : null;
  const valueAgent: LocalAgentMode =
    value.operatingMode === 'standalone' ? 'standalone' : 'claudeCodeLocal';
  const agent: LocalAgentMode = lockedAgent ?? pickedAgent ?? valueAgent;

  function renderRow(model: LocalModel): ReactElement {
    return (
      <ModelMenuRow
        key={model.id}
        name={model.id}
        hint={model.isLoaded ? localModelHint(model) : NOT_LOADED_HINT}
        isChecked={value.operatingMode === agent && value.localModel === model.id}
        isDisabled={!model.isLoaded}
        onPick={(): void => {
          onPick(agent, model.id);
        }}
      />
    );
  }

  function renderModels(): ReactElement {
    if (models === null) {
      return <p className="model-picker__message">{isLoading ? 'Modelle werden geladen …' : ''}</p>;
    }
    if (models.error !== null) {
      return (
        <p className="model-picker__message">
          LM Studio nicht erreichbar unter {models.baseUrl}. Läuft der lokale Server in LM Studio? (
          {models.error})
        </p>
      );
    }
    const loaded: LocalModel[] = models.models.filter((model: LocalModel) => model.isLoaded);
    const rest: LocalModel[] = models.models.filter((model: LocalModel) => !model.isLoaded);
    return (
      <>
        {loaded.length === 0 && (
          <p className="model-picker__message">
            <strong>Kein Modell geladen.</strong> Lade eins in LM Studio.
          </p>
        )}
        {loaded.map(renderRow)}
        {rest.length > 0 && (
          <details className="model-picker__more">
            <summary className="model-picker__more-summary">
              {rest.length} nicht geladen — in LM Studio laden
            </summary>
            {rest.map(renderRow)}
          </details>
        )}
      </>
    );
  }

  return (
    <>
      <ModelPickerTabs
        label="Lokaler Agent"
        variant="sub"
        tabs={AGENT_TABS}
        selected={agent}
        lockedTo={lockedAgent}
        onSelect={setPickedAgent}
      />
      {renderModels()}
    </>
  );
}
