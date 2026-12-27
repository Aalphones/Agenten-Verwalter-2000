import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { ModelCatalogDialog } from '@/features/settings/ModelCatalogDialog';
import { ModelProviderDialog } from '@/features/settings/ModelProviderDialog';
import type { ProviderAction } from '@/features/settings/ModelProviderDialog';
import { SettingRow } from '@/features/settings/SettingRow';
import type { ModelProviders } from '@/lib/bindings/ModelProviders';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import { listProviders, providerErrorText } from '@/lib/providers';
import './ModelProvidersRow.css';

export function ModelProvidersRow(): ReactElement {
  const [result, setResult] = useState<ModelProviders | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [action, setAction] = useState<ProviderAction | null>(null);
  const [catalogProvider, setCatalogProvider] = useState<ModelProvider | null>(null);
  const [loadVersion, setLoadVersion] = useState(0);

  useEffect(() => {
    let active = true;
    listProviders()
      .then((loaded): void => {
        if (active) setResult(loaded);
      })
      .catch((reason: unknown): void => {
        if (active) setLoadError(providerErrorText(reason));
      });
    return (): void => {
      active = false;
    };
  }, [loadVersion]);

  function reload(): void {
    setLoadError(null);
    setResult(null);
    setLoadVersion((version) => version + 1);
  }

  function changed(conflict: boolean): void {
    setAction(null);
    setNotice(conflict ? providerErrorText('conflict') : null);
    reload();
  }

  function choose(next: ProviderAction): void {
    setNotice(null);
    setAction(next);
  }

  function renderList(): ReactElement {
    if (loadError !== null) {
      return (
        <>
          <p role="alert">{loadError}</p>
          <button type="button" onClick={reload}>
            Neu laden
          </button>
        </>
      );
    }
    if (result === null) return <p role="status">Anbieter werden geladen …</p>;
    return (
      <>
        {result.cleanupPending && (
          <p role="status">
            Mindestens ein alter Schlüssel wartet auf Bereinigung. Der Verwalter versucht es beim
            nächsten Start oder bei der nächsten Änderung erneut.
          </p>
        )}
        {result.providers.length === 0 && <p>Keine Anbieter eingerichtet.</p>}
        {result.providers.length > 0 && (
          <ul className="model-providers-row__list">
            {result.providers.map((provider) => (
              <li key={provider.id} className="model-providers-row__item">
                <div className="model-providers-row__details">
                  <strong>{provider.name}</strong>
                  <span>{provider.baseUrl}</span>
                  <span>{provider.hasKey ? 'Schlüssel gespeichert' : 'Schlüssel fehlt'}</span>
                </div>
                <div className="model-providers-row__actions">
                  <button
                    type="button"
                    aria-label={`Modellkatalog von ${provider.name} öffnen`}
                    onClick={(): void => {
                      setCatalogProvider(provider);
                    }}
                  >
                    Modellkatalog
                  </button>
                  <button
                    type="button"
                    aria-label={`${provider.name} bearbeiten`}
                    onClick={(): void => {
                      choose({ kind: 'edit', provider });
                    }}
                  >
                    Bearbeiten
                  </button>
                  <button
                    type="button"
                    aria-label={`Schlüssel für ${provider.name} ersetzen`}
                    onClick={(): void => {
                      choose({ kind: 'replace', provider });
                    }}
                  >
                    Schlüssel ersetzen
                  </button>
                  <button
                    type="button"
                    aria-label={`${provider.name} löschen`}
                    onClick={(): void => {
                      choose({ kind: 'delete', provider });
                    }}
                  >
                    Löschen
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
        <button
          type="button"
          onClick={(): void => {
            choose({ kind: 'add' });
          }}
        >
          Anbieter hinzufügen
        </button>
      </>
    );
  }

  return (
    <SettingRow id="modelProviders" isStacked>
      <div className="model-providers-row">
        {notice !== null && <p role="alert">{notice}</p>}
        {renderList()}
      </div>
      {action !== null && (
        <ModelProviderDialog
          action={action}
          onClose={(): void => {
            setAction(null);
          }}
          onChanged={changed}
        />
      )}
      {catalogProvider !== null && (
        <ModelCatalogDialog
          key={`${catalogProvider.id}:${String(catalogProvider.revision)}`}
          provider={catalogProvider}
          onClose={(): void => {
            setCatalogProvider(null);
          }}
          onConflict={(): void => {
            setCatalogProvider(null);
            changed(true);
          }}
        />
      )}
    </SettingRow>
  );
}
