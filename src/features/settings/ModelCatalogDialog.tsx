import { useEffect, useId, useState } from 'react';
import type { ReactElement } from 'react';
import { Dialog } from '@/components/Dialog';
import type { CatalogError } from '@/lib/bindings/CatalogError';
import type { KeyStatus } from '@/lib/bindings/KeyStatus';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import type { ProviderCatalog } from '@/lib/bindings/ProviderCatalog';
import {
  VENICE_URL,
  loadProviderCatalog,
  providerErrorText,
  verifyProvider,
} from '@/lib/providers';
import './ModelCatalogDialog.css';

const UNKNOWN = 'Unbekannt';
const PAGE_SIZE = 25;
const TOKENS = new Intl.NumberFormat('de-DE');
const DATE = new Intl.DateTimeFormat('de-DE', { dateStyle: 'short', timeStyle: 'short' });

const CATALOG_ERRORS: Record<CatalogError, string> = {
  missingKey: 'Der API-Schlüssel fehlt.',
  keyRead: 'Der API-Schlüssel konnte nicht gelesen werden.',
  network: 'Der Anbieter konnte nicht rechtzeitig erreicht werden.',
  http: 'Der Anbieter hat den Katalogabruf abgelehnt.',
  schema: 'Der Anbieter hat einen unlesbaren oder zu großen Katalog geliefert.',
  previousRefreshFailed: 'Der letzte Katalogabruf ist fehlgeschlagen.',
};

const KEY_STATUS: Record<KeyStatus, string> = {
  unchecked: 'Ungeprüft',
  missing: 'Fehlt',
  valid: 'Gültig',
  invalid: 'Ungültig',
  accessDenied: 'Zugriff gesperrt',
  checkFailed: 'Prüfung fehlgeschlagen',
};

interface ModelCatalogDialogProps {
  provider: ModelProvider;
  onClose: () => void;
  onConflict: () => void;
}

interface CatalogAttempt {
  attempt: number;
  catalog: ProviderCatalog | null;
  failure: string | null;
}

export function ModelCatalogDialog({
  provider,
  onClose,
  onConflict,
}: ModelCatalogDialogProps): ReactElement {
  const [attempt, setAttempt] = useState(0);
  const [loaded, setLoaded] = useState<CatalogAttempt | null>(null);
  const [check, setCheck] = useState(0);
  const [verified, setVerified] = useState<{
    check: number;
    status: KeyStatus | 'conflict';
  } | null>(null);
  const [page, setPage] = useState(0);
  const titleId = useId();
  const helpId = useId();
  const canVerify = provider.baseUrl === VENICE_URL;
  const { id, revision } = provider;

  useEffect(() => {
    let active = true;
    loadProviderCatalog(id, attempt > 0)
      .then((catalog): void => {
        if (!active) return;
        if (catalog.revision !== revision) {
          setLoaded({ attempt, catalog: null, failure: 'conflict' });
          return;
        }
        setLoaded({ attempt, catalog, failure: null });
      })
      .catch((reason: unknown): void => {
        if (!active) return;
        const failure = typeof reason === 'string' ? reason : 'access';
        setLoaded((previous) => ({
          attempt,
          catalog: failure === 'conflict' ? null : (previous?.catalog ?? null),
          failure,
        }));
      });
    return (): void => {
      active = false;
    };
  }, [id, revision, attempt]);

  useEffect(() => {
    if (!canVerify) return undefined;
    let active = true;
    verifyProvider(id)
      .then((result): void => {
        if (active)
          setVerified({ check, status: result.revision === revision ? result.status : 'conflict' });
      })
      .catch((reason: unknown): void => {
        if (active)
          setVerified({ check, status: reason === 'conflict' ? 'conflict' : 'checkFailed' });
      });
    return (): void => {
      active = false;
    };
  }, [canVerify, id, revision, check]);

  const conflict = loaded?.failure === 'conflict' || verified?.status === 'conflict';
  const catalog = conflict ? null : loaded?.catalog;
  const models = catalog?.models ?? [];
  const loading = loaded?.attempt !== attempt;
  const checking = canVerify && verified?.check !== check;
  const failure = conflict ? 'conflict' : (loaded?.failure ?? null);
  const error = catalog?.error ?? null;
  const hasSnapshot = catalog?.fetchedAt != null;
  const lastPage = Math.max(0, Math.ceil(models.length / PAGE_SIZE) - 1);
  const visiblePage = Math.min(page, lastPage);

  return (
    <Dialog labelledBy={titleId} className="model-catalog-dialog" onClose={onClose}>
      <h2 id={titleId}>{provider.name} · Modellkatalog</h2>
      <div className="model-catalog-dialog__actions">
        <button
          type="button"
          disabled={loading && !conflict}
          onClick={(): void => {
            if (conflict) onConflict();
            else setAttempt((current) => current + 1);
          }}
        >
          {conflict ? 'Anbieterliste neu laden' : 'Katalog neu laden'}
        </button>
        {canVerify && (
          <button
            type="button"
            disabled={checking || conflict}
            onClick={(): void => {
              setCheck((current) => current + 1);
            }}
          >
            Schlüssel prüfen
          </button>
        )}
        <button type="button" onClick={onClose}>
          Schließen
        </button>
      </div>
      {verified?.status !== 'conflict' && !conflict && (
        <p role="status">
          API-Schlüssel ·{' '}
          {checking ? 'Prüfung läuft …' : KEY_STATUS[verified?.status ?? 'unchecked']}
        </p>
      )}
      <details>
        <summary>Zu Preisen und Schlüsselprüfung</summary>
        <p>
          Bei fehlenden Angaben oder mehreren Tarifen wird der Preis als unbekannt angezeigt. Der
          Schlüsselstatus stammt aus einer eigenen Prüfung des Anbieters.
        </p>
      </details>
      {loading && !conflict && <p role="status">Katalog wird geladen …</p>}
      {(!loading || conflict) && (failure !== null || error !== null) && (
        <p role="alert">
          {failure !== null ? providerErrorText(failure) : error !== null && CATALOG_ERRORS[error]}
          {hasSnapshot && ' Der gespeicherte Katalog ist veraltet.'}
        </p>
      )}
      {catalog?.fetchedAt != null && (
        <p>
          Stand ·{' '}
          <time dateTime={catalog.fetchedAt}>{DATE.format(new Date(catalog.fetchedAt))}</time>
        </p>
      )}
      {hasSnapshot && models.length === 0 && <p>Der Katalog enthält keine Textmodelle.</p>}
      {models.length > 0 && (
        <>
          <p id={helpId}>Preise in USD je Million Tokens</p>
          <div
            className="model-catalog-dialog__table"
            role="region"
            aria-label="Modelle und Preise"
            tabIndex={0}
          >
            <table aria-describedby={helpId}>
              <thead>
                <tr>
                  <th scope="col">Modell</th>
                  <th scope="col">Kontext</th>
                  <th scope="col">Tools</th>
                  <th scope="col">Eingabe</th>
                  <th scope="col">Ausgabe</th>
                  <th scope="col">Cache lesen</th>
                  <th scope="col">Cache schreiben</th>
                </tr>
              </thead>
              <tbody>
                {models
                  .slice(visiblePage * PAGE_SIZE, (visiblePage + 1) * PAGE_SIZE)
                  .map((model) => (
                    <tr key={model.id}>
                      <th scope="row">
                        {model.id}
                        {model.offline && <small>Offline</small>}
                      </th>
                      <td>
                        {model.contextTokens === null
                          ? UNKNOWN
                          : TOKENS.format(model.contextTokens)}
                      </td>
                      <td>
                        {model.tools === null ? UNKNOWN : model.tools ? 'Verfügbar' : 'Gesperrt'}
                      </td>
                      <td>{model.inputUsdPerMillion ?? UNKNOWN}</td>
                      <td>{model.outputUsdPerMillion ?? UNKNOWN}</td>
                      <td>{model.cacheReadUsdPerMillion ?? UNKNOWN}</td>
                      <td>{model.cacheWriteUsdPerMillion ?? UNKNOWN}</td>
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
          {lastPage > 0 && (
            <div className="model-catalog-dialog__actions">
              <button
                type="button"
                disabled={visiblePage === 0}
                onClick={(): void => {
                  setPage(visiblePage - 1);
                }}
              >
                Zurück
              </button>
              <span role="status">
                Seite {visiblePage + 1} von {lastPage + 1}
              </span>
              <button
                type="button"
                disabled={visiblePage === lastPage}
                onClick={(): void => {
                  setPage(visiblePage + 1);
                }}
              >
                Weiter
              </button>
            </div>
          )}
        </>
      )}
    </Dialog>
  );
}
