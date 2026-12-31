import { useEffect, useId, useState } from 'react';
import type { ChangeEvent, ReactElement } from 'react';
import { ModelCatalogDialog } from '@/components/ModelCatalogDialog';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { useProviderCatalogState } from '@/features/sessions/useProviderCatalog';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import type { CloudChoice } from '@/lib/bindings/CloudChoice';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import {
  CATALOG_ERROR_TEXT,
  formatModelHint,
  isCatalogModelUsable,
  modelDisplayName,
} from '@/lib/modelCatalog';
import { loadRecentProviderModels, providerErrorText } from '@/lib/providers';
import './ModelPicker.css';

interface ModelPickerCloudPanelProps {
  providers: readonly ModelProvider[];
  provider: ModelProvider | undefined;
  selected: CloudChoice | null;
  lockedMode: OperatingMode | null;
  onPickProvider: (providerId: string) => void;
  onPick: (choice: CloudChoice, model: CatalogModel) => void;
}

const MAX_RECENT_MODELS = 3;

export function ModelPickerCloudPanel({
  providers,
  provider,
  selected,
  lockedMode,
  onPickProvider,
  onPick,
}: ModelPickerCloudPanelProps): ReactElement | null {
  const selectId: string = useId();
  const isLegacyCloud: boolean = lockedMode !== null && lockedMode !== 'standalone';
  const isLocked: boolean = lockedMode !== null;

  if (isLegacyCloud) {
    return (
      <p className="model-picker__message" role="note">
        Cloud-Modelle laufen nur über Autark. Starte eine neue Session.
      </p>
    );
  }

  return (
    <div className="model-picker__cloud">
      {!isLocked && provider !== undefined && providers.length > 1 && (
        <div className="model-picker__cloud-provider">
          <label htmlFor={selectId}>Anbieter</label>
          <select
            id={selectId}
            value={provider.id}
            onChange={(event: ChangeEvent<HTMLSelectElement>): void => {
              onPickProvider(event.currentTarget.value);
            }}
          >
            {providers.map((candidate: ModelProvider): ReactElement => (
              <option key={candidate.id} value={candidate.id}>
                {candidate.name}
              </option>
            ))}
          </select>
        </div>
      )}
      {provider !== undefined && (
        <CloudPanelBody
          key={provider.id}
          provider={provider}
          selectedModelId={selected?.providerId === provider.id ? selected.modelId : null}
          onPick={onPick}
        />
      )}
    </div>
  );
}

interface CloudPanelBodyProps {
  provider: ModelProvider;
  selectedModelId: string | null;
  onPick: (choice: CloudChoice, model: CatalogModel) => void;
}

function CloudPanelBody({ provider, selectedModelId, onPick }: CloudPanelBodyProps): ReactElement {
  const [recentIds, setRecentIds] = useState<readonly string[]>([]);
  const [isCatalogOpen, setIsCatalogOpen] = useState<boolean>(false);
  const { catalog, isLoading, failure } = useProviderCatalogState(provider.id);

  useEffect(() => {
    let active = true;
    loadRecentProviderModels(provider.id).then(
      (ids: string[]): void => {
        if (active) {
          setRecentIds(ids);
        }
      },
      (): void => {
        if (active) {
          setRecentIds([]);
        }
      },
    );
    return (): void => {
      active = false;
    };
  }, [provider.id]);

  const models: readonly CatalogModel[] = catalog?.models ?? [];
  const hasCurrentRevision: boolean =
    catalog !== null && catalog.catalogRevision === provider.revision;
  const byId = new Map<string, CatalogModel>(
    models.map((model: CatalogModel): [string, CatalogModel] => [model.id, model]),
  );
  const defaultId: string | null = provider.defaultModelId;
  const defaultModel: CatalogModel | undefined =
    defaultId === null ? undefined : byId.get(defaultId);
  const recentModels: CatalogModel[] = recentIds
    .filter((id: string): boolean => id !== defaultId)
    .map((id: string): CatalogModel | undefined => byId.get(id))
    .filter((model: CatalogModel | undefined): model is CatalogModel => model !== undefined)
    .slice(0, MAX_RECENT_MODELS);

  function chooseModel(model: CatalogModel): void {
    onPick({ providerId: provider.id, modelId: model.id }, model);
  }

  function renderStandard(): ReactElement {
    if (defaultId === null) {
      return (
        <p className="model-picker__message">
          Noch kein Standardmodell. Lege eins in den Einstellungen fest.
        </p>
      );
    }
    if (defaultModel !== undefined) {
      return (
        <ModelMenuRow
          name={modelDisplayName(defaultModel)}
          hint={formatModelHint(defaultModel)}
          isChecked={selectedModelId === defaultModel.id}
          isDisabled={!hasCurrentRevision || !isCatalogModelUsable(defaultModel)}
          isMenuItem={false}
          onPick={(): void => {
            chooseModel(defaultModel);
          }}
        />
      );
    }
    if (isLoading) {
      return (
        <p className="model-picker__message" role="status">
          Modelle werden geladen …
        </p>
      );
    }
    if (hasCurrentRevision) {
      return (
        <p className="model-picker__message" role="status">
          Nicht mehr im Katalog: {defaultId}
        </p>
      );
    }
    return <p className="model-picker__message">{defaultId}</p>;
  }

  function renderNotice(): ReactElement | null {
    if (failure !== null) {
      return (
        <p className="model-picker__message" role="status">
          {providerErrorText(failure)}
        </p>
      );
    }
    if (catalog?.error != null) {
      return (
        <p className="model-picker__message" role="status">
          {CATALOG_ERROR_TEXT[catalog.error]}
        </p>
      );
    }
    if (isLoading && models.length === 0 && defaultId === null) {
      return (
        <p className="model-picker__message" role="status">
          Modelle werden geladen …
        </p>
      );
    }
    if (!isLoading && catalog !== null && !hasCurrentRevision && models.length > 0) {
      return (
        <p className="model-picker__message" role="status">
          Der Katalog stammt aus einer älteren Anbieterkonfiguration.
        </p>
      );
    }
    return null;
  }

  const browseLabel: string =
    catalog?.fetchedAt != null
      ? `Alle ${String(models.length)} Modelle durchsuchen …`
      : 'Modelle durchsuchen …';

  return (
    <>
      <div className="model-picker__section">Standard für {provider.name}</div>
      {renderStandard()}
      {renderNotice()}
      {recentModels.length > 0 && (
        <>
          <div className="model-picker__section">Zuletzt benutzt</div>
          {recentModels.map((model: CatalogModel): ReactElement => (
            <ModelMenuRow
              key={model.id}
              name={modelDisplayName(model)}
              hint={formatModelHint(model)}
              isChecked={selectedModelId === model.id}
              isDisabled={!hasCurrentRevision || !isCatalogModelUsable(model)}
              isMenuItem={false}
              onPick={(): void => {
                chooseModel(model);
              }}
            />
          ))}
        </>
      )}
      <button
        type="button"
        className="model-picker__browse"
        onClick={(): void => {
          setIsCatalogOpen(true);
        }}
      >
        <SearchIcon />
        <span>{browseLabel}</span>
      </button>
      {isCatalogOpen && (
        <ModelCatalogDialog
          providerId={provider.id}
          purpose="session"
          selectedModelId={selectedModelId}
          onChoose={(model: CatalogModel): void => {
            setIsCatalogOpen(false);
            chooseModel(model);
          }}
          onClose={(): void => {
            setIsCatalogOpen(false);
          }}
        />
      )}
    </>
  );
}

function SearchIcon(): ReactElement {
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
      <circle cx="7" cy="7" r="4.5" />
      <path d="m10.5 10.5 3.5 3.5" />
    </svg>
  );
}
