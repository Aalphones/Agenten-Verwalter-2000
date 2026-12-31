import type { ReactElement } from 'react';
import { ModelCatalogRow } from '@/components/ModelCatalogRow';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import { CATALOG_PAGE_SIZE } from '@/lib/modelCatalog';
import './ModelCatalogDialog.css';

const SKELETON_COUNT = 6;
const SKELETON_KEYS: readonly number[] = Array.from(
  { length: SKELETON_COUNT },
  (_value: unknown, index: number): number => index,
);

interface ModelCatalogListProps {
  models: readonly CatalogModel[];
  matches: readonly CatalogModel[];
  providerName: string;
  defaultModelId: string | null;
  selectedModelId: string | null;
  isSettings: boolean;
  isProviderMissing: boolean;
  isLoading: boolean;
  errorText: string | null;
  hasRevisionMismatch: boolean;
  stand: string | null;
  search: string;
  filterCount: number;
  openModelId: string | null;
  shownLimit: number;
  onToggleModel: (modelId: string) => void;
  onChoose: (model: CatalogModel) => void;
  onShowMore: () => void;
  onRefresh: () => void;
  onReset: () => void;
  onClose: () => void;
}

export function ModelCatalogList({
  models,
  matches,
  providerName,
  defaultModelId,
  selectedModelId,
  isSettings,
  isProviderMissing,
  isLoading,
  errorText,
  hasRevisionMismatch,
  stand,
  search,
  filterCount,
  openModelId,
  shownLimit,
  onToggleModel,
  onChoose,
  onShowMore,
  onRefresh,
  onReset,
  onClose,
}: ModelCatalogListProps): ReactElement {
  if (isProviderMissing) {
    return (
      <div className="model-catalog-dialog__state" role="alert">
        <strong>Der Anbieter wurde entfernt oder geändert.</strong>
        <button type="button" className="model-catalog-dialog__btn" onClick={onClose}>
          Schließen
        </button>
      </div>
    );
  }
  if (isLoading) {
    return (
      <>
        <p role="status" className="model-catalog-dialog__status">
          Katalog wird geladen …
        </p>
        {SKELETON_KEYS.map((key: number): ReactElement => (
          <div key={key} className="model-catalog-dialog__skeleton" aria-hidden="true" />
        ))}
      </>
    );
  }
  if (errorText !== null && models.length === 0) {
    return (
      <div className="model-catalog-dialog__state" role="alert">
        <strong>{errorText}</strong>
        {stand !== null && <span>Gezeigt würde der gespeicherte Katalog vom {stand}.</span>}
        <button type="button" className="model-catalog-dialog__btn" onClick={onRefresh}>
          Erneut laden
        </button>
      </div>
    );
  }
  if (models.length === 0) {
    return (
      <div className="model-catalog-dialog__state">
        <strong>Der Katalog enthält keine Textmodelle.</strong>
        <button type="button" className="model-catalog-dialog__btn" onClick={onRefresh}>
          Erneut laden
        </button>
      </div>
    );
  }
  const remaining: number = matches.length - shownLimit;
  const showBanner: boolean = errorText !== null || hasRevisionMismatch;
  const bannerHeadline: string =
    errorText ?? 'Der Katalog stammt aus einer älteren Anbieterkonfiguration.';
  const filterWord: string = filterCount === 1 ? 'Filter' : 'Filtern';
  return (
    <>
      {showBanner && (
        <div className="model-catalog-dialog__banner" role="alert">
          <span>
            <strong>{bannerHeadline}</strong>
            {stand !== null && ` Gezeigt wird der gespeicherte Katalog vom ${stand}.`}
            {hasRevisionMismatch && ' Lade den Katalog neu, um ein Modell zu wählen.'}
          </span>
          <button type="button" className="model-catalog-dialog__btn" onClick={onRefresh}>
            Erneut laden
          </button>
        </div>
      )}
      {matches.length === 0 && (
        <div className="model-catalog-dialog__state">
          <strong>Kein Modell passt.</strong>
          {search.trim().length > 0 && (
            <span>
              Suche „{search}“ mit {String(filterCount)} {filterWord}.
            </span>
          )}
          {search.trim().length === 0 && filterCount > 0 && (
            <span>{String(filterCount)} Filter aktiv.</span>
          )}
          <button type="button" className="model-catalog-dialog__btn" onClick={onReset}>
            Suche und Filter zurücksetzen
          </button>
        </div>
      )}
      {matches.slice(0, shownLimit).map((model: CatalogModel): ReactElement => (
        <ModelCatalogRow
          key={model.id}
          model={model}
          providerName={providerName}
          isDefault={model.id === defaultModelId}
          isCurrent={model.id === selectedModelId}
          isSettings={isSettings}
          isStale={hasRevisionMismatch}
          isOpen={openModelId === model.id}
          onToggle={(): void => {
            onToggleModel(model.id);
          }}
          onChoose={onChoose}
        />
      ))}
      {remaining > 0 && (
        <div className="model-catalog-dialog__state">
          <button type="button" className="model-catalog-dialog__btn" onClick={onShowMore}>
            Weitere {String(Math.min(CATALOG_PAGE_SIZE, remaining))} zeigen
          </button>
        </div>
      )}
    </>
  );
}
