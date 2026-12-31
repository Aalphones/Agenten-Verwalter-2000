import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { ModelProviderCard } from '@/features/settings/ModelProviderCard';
import { ModelProviderDialog } from '@/features/settings/ModelProviderDialog';
import type { ProviderAction } from '@/features/settings/ModelProviderDialog';
import { SettingRow } from '@/features/settings/SettingRow';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import type { ModelProviders } from '@/lib/bindings/ModelProviders';
import { listProviders, providerErrorText } from '@/lib/providers';
import './ModelProvidersRow.css';

export function ModelProvidersRow(): ReactElement {
  const [result, setResult] = useState<ModelProviders | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [action, setAction] = useState<ProviderAction | null>(null);
  const [loadVersion, setLoadVersion] = useState<number>(0);

  useEffect(() => {
    let active = true;
    listProviders()
      .then((loaded: ModelProviders): void => {
        if (active) {
          setResult(loaded);
          setLoadError(null);
        }
      })
      .catch((reason: unknown): void => {
        if (active) {
          setLoadError(providerErrorText(reason));
        }
      });
    return (): void => {
      active = false;
    };
  }, [loadVersion]);

  function reload(): void {
    setLoadError(null);
    setResult(null);
    setLoadVersion((version: number): number => version + 1);
  }

  function refreshList(): void {
    setLoadError(null);
    setLoadVersion((version: number): number => version + 1);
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
    if (loadError !== null && result === null) {
      return (
        <>
          <p role="alert" className="model-providers-row__error">
            {loadError}
          </p>
          <button type="button" className="model-providers-row__add" onClick={reload}>
            Neu laden
          </button>
        </>
      );
    }
    if (result === null) {
      return <p role="status">Anbieter werden geladen …</p>;
    }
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
            {result.providers.map((provider: ModelProvider): ReactElement => (
              <ModelProviderCard
                key={provider.id}
                provider={provider}
                onAction={choose}
                onDefaultSaved={(): void => {
                  setNotice(null);
                  refreshList();
                }}
                onConflict={(): void => {
                  setNotice(providerErrorText('conflict'));
                  reload();
                }}
                onError={setNotice}
              />
            ))}
          </ul>
        )}
        <button
          type="button"
          className="model-providers-row__add"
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
        {notice !== null && (
          <p role="alert" className="model-providers-row__error">
            {notice}
          </p>
        )}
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
    </SettingRow>
  );
}
