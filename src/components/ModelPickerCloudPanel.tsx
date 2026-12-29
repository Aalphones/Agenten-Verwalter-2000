import { useEffect, useId, useState } from 'react';
import type { ReactElement } from 'react';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { ModelPickerTabs } from '@/components/ModelPickerTabs';
import type { ModelPickerTab } from '@/components/ModelPickerTabs';
import { CLOUD_TRANSFER_NOTE } from '@/lib/agentChoice';
import type { LocalAgentMode } from '@/lib/agentChoice';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import type { CloudChoice } from '@/lib/bindings/CloudChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import type { ProviderCatalog } from '@/lib/bindings/ProviderCatalog';
import { loadProviderCatalog, providerErrorText } from '@/lib/providers';
import { effortLabel } from '@/lib/labels';

const AGENT_TABS: readonly ModelPickerTab<LocalAgentMode>[] = [
  { id: 'claudeCodeLocal', label: 'Claude Code' },
  { id: 'standalone', label: 'Autark' },
];
const AGENT_NOTES: Record<LocalAgentMode, string> = {
  claudeCodeLocal:
    'Claude-Kommandozeile mit ihren Werkzeugen, Skills und Hooks; das Modell läuft beim Anbieter. Ohne Websuche.',
  standalone: 'Eigener, kleinerer Agent des Verwalters ohne Claude-Kommandozeile.',
};

interface ModelPickerCloudPanelProps {
  providers: readonly ModelProvider[];
  selected: CloudChoice | null;
  /** Wer mit dem gewählten Modell arbeitet; ohne Wahl die Vorgabe. */
  agent: LocalAgentMode;
  locked: boolean;
  effort: Effort | undefined;
  onPick: (agent: LocalAgentMode, choice: CloudChoice, effort?: Effort) => void;
}

const PAGE_SIZE = 25;
const TOKENS = new Intl.NumberFormat('de-DE');

export function ModelPickerCloudPanel({
  providers,
  selected,
  agent,
  locked,
  effort,
  onPick,
}: ModelPickerCloudPanelProps): ReactElement {
  const [pickedAgent, setPickedAgent] = useState<LocalAgentMode | null>(null);
  const shownAgent: LocalAgentMode = locked ? agent : (pickedAgent ?? agent);
  const [pickedProvider, setPickedProvider] = useState<string | null>(null);
  const providerId = locked
    ? selected?.providerId
    : (pickedProvider ?? selected?.providerId ?? providers[0]?.id);
  const provider = providers.find(({ id }) => id === providerId);
  const fieldId = useId();

  return (
    <div className="model-picker__cloud">
      <ModelPickerTabs
        label="Agent für das Cloud-Modell"
        variant="sub"
        tabs={AGENT_TABS}
        selected={shownAgent}
        lockedTo={locked ? agent : null}
        onSelect={setPickedAgent}
      />
      <p className="model-picker__cloud-host">{AGENT_NOTES[shownAgent]}</p>
      {locked ? (
        provider !== undefined && <strong>{provider.name}</strong>
      ) : (
        <>
          <label htmlFor={fieldId}>Cloud-Anbieter</label>
          <select
            id={fieldId}
            value={providerId ?? ''}
            onChange={(event): void => {
              setPickedProvider(event.currentTarget.value);
            }}
          >
            {provider === undefined && <option value={providerId}>Anbieter nicht verfügbar</option>}
            {providers.map(({ id, name }) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </>
      )}
      {provider !== undefined && (
        <CloudModels
          key={`${provider.id}/${String(provider.revision)}`}
          provider={provider}
          selectedModel={selected?.providerId === provider.id ? selected.modelId : null}
          effort={effort}
          onPick={(choice, picked): void => {
            onPick(shownAgent, choice, picked);
          }}
        />
      )}
    </div>
  );
}

interface CloudModelsProps {
  provider: ModelProvider;
  selectedModel: string | null;
  effort: Effort | undefined;
  onPick: (choice: CloudChoice, effort?: Effort) => void;
}

function CloudModels({ provider, selectedModel, effort, onPick }: CloudModelsProps): ReactElement {
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<{
    attempt: number;
    catalog: ProviderCatalog | null;
    error: string | null;
  } | null>(null);
  const [picked, setPicked] = useState<string | null>(null);
  const [pickedEffort, setPickedEffort] = useState<Effort | undefined>(undefined);
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(PAGE_SIZE);
  const { id, revision, baseUrl } = provider;
  const searchId = useId();
  const transferId = useId();
  const effortId = useId();

  useEffect(() => {
    let active = true;
    loadProviderCatalog(id, attempt > 0).then(
      (catalog): void => {
        if (!active) return;
        const conflict = catalog.revision !== revision;
        setLoaded({
          attempt,
          catalog: conflict ? null : catalog,
          error: conflict ? 'Der Anbieter wurde geändert. Öffne das Modellmenü erneut.' : null,
        });
      },
      (reason: unknown): void => {
        if (active) setLoaded({ attempt, catalog: null, error: providerErrorText(reason) });
      },
    );
    return (): void => {
      active = false;
    };
  }, [id, revision, attempt]);

  const loading = loaded?.attempt !== attempt;
  const catalog = loaded?.catalog;
  const models = catalog?.models ?? [];
  const currentRevision = catalog?.catalogRevision === revision;
  const matches = models.filter((model) =>
    model.id.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()),
  );
  const selected = models.find(({ id: modelId }) => modelId === (picked ?? selectedModel));
  const efforts = selected?.reasoningEfforts ?? [];
  const requestedEffort = pickedEffort ?? effort;
  const shownEffort = efforts.find((candidate) => candidate === requestedEffort);
  const canApply = !loading && currentRevision && selected !== undefined && modelEnabled(selected);

  return (
    <>
      <p className="model-picker__cloud-host">Host {new URL(baseUrl).host}</p>
      <p id={transferId} className="model-picker__cloud-host">
        {CLOUD_TRANSFER_NOTE}
      </p>
      <button
        type="button"
        className="model-picker__cloud-action"
        disabled={loading}
        onClick={(): void => {
          setAttempt((previous) => previous + 1);
        }}
      >
        Katalog neu laden
      </button>
      {loading && <p role="status">Modelle werden geladen …</p>}
      {loaded?.error != null && <p role="status">{loaded.error}</p>}
      {catalog?.error != null && (
        <p role="status">
          {models.length > 0
            ? 'Der gezeigte Katalog ist veraltet.'
            : 'Der Modellkatalog konnte nicht geladen werden.'}
        </p>
      )}
      {!loading &&
        currentRevision &&
        selectedModel !== null &&
        !models.some(({ id: modelId }) => modelId === selectedModel) && (
          <p role="status">Das gewählte Modell ist im Katalog nicht mehr verfügbar.</p>
        )}
      {models.length > 0 && !currentRevision && (
        <p role="status">Lade den Katalog für die aktuelle Anbieterkonfiguration neu.</p>
      )}
      {!loading && catalog != null && catalog.error === null && models.length === 0 && (
        <p role="status">Der Anbieter hat keine Modelle im Katalog.</p>
      )}
      {models.length > 0 && (
        <>
          <label htmlFor={searchId}>Modelle suchen</label>
          <input
            id={searchId}
            type="search"
            value={query}
            onChange={(event): void => {
              setQuery(event.currentTarget.value);
              setLimit(PAGE_SIZE);
            }}
          />
          {matches.length === 0 && <p role="status">Keine passenden Modelle.</p>}
          <div role="menu" aria-label="Cloud-Modelle">
            {matches.slice(0, limit).map((model) => (
              <ModelMenuRow
                key={model.id}
                name={model.id}
                hint={modelHint(model)}
                isChecked={model.id === (picked ?? selectedModel)}
                isDisabled={loading || !currentRevision || !modelEnabled(model)}
                onPick={(): void => {
                  setPicked(model.id);
                  setPickedEffort(undefined);
                }}
              />
            ))}
          </div>
          {matches.length > limit && (
            <button
              type="button"
              className="model-picker__cloud-action"
              onClick={(): void => {
                setLimit(limit + PAGE_SIZE);
              }}
            >
              Weitere Modelle anzeigen
            </button>
          )}
          {effort !== undefined && efforts.length > 0 && (
            <div className="model-picker__cloud">
              <label htmlFor={effortId}>Denkaufwand</label>
              <select
                id={effortId}
                value={shownEffort ?? ''}
                disabled={!canApply}
                onChange={(event): void => {
                  const value = event.currentTarget.value;
                  setPickedEffort(efforts.find((candidate) => candidate === value));
                }}
              >
                {shownEffort === undefined && (
                  <option value="" disabled>
                    Modellstandard
                  </option>
                )}
                {efforts.map((candidate) => (
                  <option key={candidate} value={candidate}>
                    {effortLabel(candidate)}
                  </option>
                ))}
              </select>
            </div>
          )}
          <button
            type="button"
            className="model-picker__cloud-action"
            aria-describedby={transferId}
            disabled={!canApply}
            onClick={(): void => {
              if (canApply) onPick({ providerId: id, modelId: selected.id }, pickedEffort);
            }}
          >
            Cloud-Modell übernehmen
          </button>
        </>
      )}
    </>
  );
}

function modelEnabled(model: CatalogModel): boolean {
  return !model.offline && model.tools !== false;
}

function modelHint(model: CatalogModel): string {
  const hints: string[] = [];
  if (model.offline) hints.push('Offline');
  if (model.tools === false) hints.push('Werkzeuge nicht unterstützt');
  if (model.tools === null) hints.push('Werkzeuge ungeprüft');
  if (model.contextTokens !== null)
    hints.push(`${TOKENS.format(model.contextTokens)} Kontext-Token`);
  if (model.maxOutput !== null) hints.push(`${TOKENS.format(model.maxOutput)} Ausgabe-Token`);
  if (model.vision === true) hints.push('Bilder');
  if (model.inputUsdPerMillion !== null || model.outputUsdPerMillion !== null) {
    hints.push(
      `${model.inputUsdPerMillion ?? '–'} / ${model.outputUsdPerMillion ?? '–'} USD je Mio. Token (Ein-/Ausgabe)`,
    );
  }
  return hints.join(' · ');
}
