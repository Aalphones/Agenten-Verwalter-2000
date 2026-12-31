import { useId, useState } from 'react';
import type { ReactElement } from 'react';
import { ModelCatalogDialog } from '@/components/ModelCatalogDialog';
import { useProviderCatalogState } from '@/features/sessions/useProviderCatalog';
import type { ProviderAction } from '@/features/settings/ModelProviderDialog';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import type { KeyStatus } from '@/lib/bindings/KeyStatus';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import {
  CATALOG_ERROR_TEXT,
  formatCatalogStand,
  formatModelHint,
  modelDisplayName,
} from '@/lib/modelCatalog';
import {
  VENICE_URL,
  providerErrorText,
  setProviderDefaultModel,
  verifyProvider,
} from '@/lib/providers';
import './ModelProvidersRow.css';

const KEY_STATUS: Record<KeyStatus, string> = {
  unchecked: 'Ungeprüft',
  missing: 'Fehlt',
  valid: 'Gültig',
  invalid: 'Ungültig',
  accessDenied: 'Zugriff gesperrt',
  checkFailed: 'Prüfung fehlgeschlagen',
};

interface ModelProviderCardProps {
  provider: ModelProvider;
  onAction: (action: ProviderAction) => void;
  onDefaultSaved: () => void;
  onConflict: () => void;
  onError: (message: string) => void;
}

export function ModelProviderCard({
  provider,
  onAction,
  onDefaultSaved,
  onConflict,
  onError,
}: ModelProviderCardProps): ReactElement {
  const [isCatalogOpen, setIsCatalogOpen] = useState<boolean>(false);
  const [isCheckingKey, setIsCheckingKey] = useState<boolean>(false);
  const [keyStatus, setKeyStatus] = useState<KeyStatus | null>(null);
  const [isSavingDefault, setIsSavingDefault] = useState<boolean>(false);
  const defaultLabelId: string = useId();
  const { catalog, isLoading } = useProviderCatalogState(provider.id);

  const canVerify: boolean = provider.baseUrl === VENICE_URL;
  const models: readonly CatalogModel[] = catalog?.models ?? [];
  const stand: string | null = formatCatalogStand(catalog?.fetchedAt ?? null);
  const defaultModel: CatalogModel | undefined =
    provider.defaultModelId === null
      ? undefined
      : models.find((model: CatalogModel): boolean => model.id === provider.defaultModelId);

  const metaParts: string[] = [provider.hasKey ? 'Schlüssel gespeichert' : 'Schlüssel fehlt'];
  if (catalog !== null && (models.length > 0 || catalog.fetchedAt !== null)) {
    metaParts.push(models.length === 1 ? '1 Modell' : `${String(models.length)} Modelle`);
  }
  if (stand !== null) {
    metaParts.push(`Stand ${stand}`);
  }

  function handleVerifyKey(): void {
    if (isCheckingKey) {
      return;
    }
    setIsCheckingKey(true);
    verifyProvider(provider.id)
      .then((verification): void => {
        if (verification.revision !== provider.revision) {
          onConflict();
          return;
        }
        setKeyStatus(verification.status);
      })
      .catch((reason: unknown): void => {
        if (reason === 'conflict') {
          onConflict();
          return;
        }
        setKeyStatus('checkFailed');
      })
      .finally((): void => {
        setIsCheckingKey(false);
      });
  }

  function handleChooseDefault(model: CatalogModel): void {
    setIsCatalogOpen(false);
    setIsSavingDefault(true);
    setProviderDefaultModel(provider.id, model.id)
      .then((): void => {
        onDefaultSaved();
      })
      .catch((reason: unknown): void => {
        if (reason === 'conflict') {
          onConflict();
          return;
        }
        onError(providerErrorText(reason));
      })
      .finally((): void => {
        setIsSavingDefault(false);
      });
  }

  function renderDefaultButtonContent(): ReactElement {
    if (provider.defaultModelId === null) {
      return <span>Noch keins gewählt</span>;
    }
    if (defaultModel !== undefined) {
      return (
        <span>
          <b>{modelDisplayName(defaultModel)}</b>{' '}
          <span className="model-providers-row__muted">· {formatModelHint(defaultModel)}</span>
        </span>
      );
    }
    if (
      !isLoading &&
      catalog?.catalogRevision === provider.revision &&
      catalog.fetchedAt !== null
    ) {
      return <span>Nicht mehr im Katalog: {provider.defaultModelId}</span>;
    }
    return <span>{provider.defaultModelId}</span>;
  }

  return (
    <li className="model-providers-row__card">
      <div className="model-providers-row__top">
        <div className="model-providers-row__details">
          <strong>{provider.name}</strong>
          <span>{provider.baseUrl}</span>
          <span>{metaParts.join(' · ')}</span>
        </div>
        <div className="model-providers-row__actions">
          <button
            type="button"
            className="model-providers-row__btn"
            aria-label={`${provider.name} bearbeiten`}
            onClick={(): void => {
              onAction({ kind: 'edit', provider });
            }}
          >
            Bearbeiten
          </button>
          {canVerify && (
            <button
              type="button"
              className="model-providers-row__btn"
              aria-label={`Schlüssel für ${provider.name} prüfen`}
              disabled={isCheckingKey}
              onClick={handleVerifyKey}
            >
              Schlüssel prüfen
            </button>
          )}
          <button
            type="button"
            className="model-providers-row__btn"
            aria-label={`Schlüssel für ${provider.name} ersetzen`}
            onClick={(): void => {
              onAction({ kind: 'replace', provider });
            }}
          >
            Schlüssel ersetzen
          </button>
          <button
            type="button"
            className="model-providers-row__btn"
            aria-label={`${provider.name} löschen`}
            onClick={(): void => {
              onAction({ kind: 'delete', provider });
            }}
          >
            Löschen
          </button>
        </div>
      </div>
      {(isCheckingKey || keyStatus !== null) && (
        <p className="model-providers-row__status" role="status">
          API-Schlüssel · {isCheckingKey ? 'Prüfung läuft …' : KEY_STATUS[keyStatus ?? 'unchecked']}
        </p>
      )}
      {catalog?.error != null && (
        <p className="model-providers-row__error" role="alert">
          {CATALOG_ERROR_TEXT[catalog.error]}
          {models.length > 0 && ' Der gespeicherte Katalog ist veraltet.'}
        </p>
      )}
      <div className="model-providers-row__default">
        <span id={defaultLabelId} className="model-providers-row__default-label">
          Standardmodell
        </span>
        <button
          type="button"
          className="model-providers-row__default-btn"
          aria-describedby={defaultLabelId}
          aria-disabled={isSavingDefault}
          onClick={(): void => {
            if (!isSavingDefault) setIsCatalogOpen(true);
          }}
        >
          {renderDefaultButtonContent()}
          <SearchIcon />
        </button>
        <span className="model-providers-row__muted">
          Ist vorgewählt, sobald du „Cloud“ anklickst.
        </span>
        {isSavingDefault && <span role="status">Standardmodell wird gespeichert …</span>}
      </div>
      {isCatalogOpen && (
        <ModelCatalogDialog
          providerId={provider.id}
          purpose="settings"
          selectedModelId={provider.defaultModelId}
          onChoose={handleChooseDefault}
          onClose={(): void => {
            setIsCatalogOpen(false);
          }}
        />
      )}
    </li>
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
