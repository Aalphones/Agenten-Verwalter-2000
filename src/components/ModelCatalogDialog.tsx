import { useId, useMemo, useRef, useState } from 'react';
import type { ReactElement } from 'react';
import { Dialog } from '@/components/Dialog';
import { ModelCatalogFilters } from '@/components/ModelCatalogFilters';
import { ModelCatalogList } from '@/components/ModelCatalogList';
import { useModelProviders } from '@/features/sessions/useModelProviders';
import { useProviderCatalogState } from '@/features/sessions/useProviderCatalog';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import {
  CATALOG_ALL_FAMILIES,
  CATALOG_ERROR_TEXT,
  CATALOG_PAGE_SIZE,
  countCatalogFamilies,
  filterAndSortModels,
  formatCatalogStand,
} from '@/lib/modelCatalog';
import type { CatalogFamilyCount, CatalogFilterKey, CatalogSortKey } from '@/lib/modelCatalog';
import { providerErrorText, providerHost } from '@/lib/providers';
import './ModelCatalogDialog.css';

export type ModelCatalogPurpose = 'session' | 'settings';

interface ModelCatalogDialogProps {
  providerId: string;
  purpose: ModelCatalogPurpose;
  selectedModelId: string | null;
  onChoose: (model: CatalogModel) => void;
  onClose: () => void;
}

export function ModelCatalogDialog(props: ModelCatalogDialogProps): ReactElement {
  return <ModelCatalogDialogContent key={props.providerId} {...props} />;
}

function ModelCatalogDialogContent({
  providerId,
  purpose,
  selectedModelId,
  onChoose,
  onClose,
}: ModelCatalogDialogProps): ReactElement {
  const [search, setSearch] = useState<string>('');
  const [family, setFamily] = useState<string>(CATALOG_ALL_FAMILIES);
  const [sort, setSort] = useState<CatalogSortKey>('new');
  const [filters, setFilters] = useState<ReadonlySet<CatalogFilterKey>>(() => new Set());
  const [openModelId, setOpenModelId] = useState<string | null>(null);
  const [shownLimit, setShownLimit] = useState<number>(CATALOG_PAGE_SIZE);
  const listRef = useRef<HTMLDivElement>(null);
  const titleId: string = useId();
  const providers: readonly ModelProvider[] | null = useModelProviders(true);
  const { catalog, isLoading, failure, refresh } = useProviderCatalogState(providerId);

  const provider: ModelProvider | undefined = providers?.find(
    (entry: ModelProvider): boolean => entry.id === providerId,
  );
  const providerName: string = provider?.name ?? 'Anbieter';
  const host: string | null = provider === undefined ? null : providerHost(provider.baseUrl);
  const stand: string | null = formatCatalogStand(catalog?.fetchedAt ?? null);
  const models: readonly CatalogModel[] = useMemo(
    (): readonly CatalogModel[] => catalog?.models ?? [],
    [catalog],
  );
  const hasRevisionMismatch: boolean =
    catalog?.catalogRevision != null &&
    catalog.catalogRevision !== (provider?.revision ?? catalog.revision);
  const isSettings: boolean = purpose === 'settings';
  const subtitle: string = [
    providerName,
    host,
    stand === null ? null : `Stand ${stand}`,
    'Preise in USD je Million Token',
  ]
    .filter((part: string | null): part is string => part !== null)
    .join(' · ');
  const families: CatalogFamilyCount[] = useMemo(
    (): CatalogFamilyCount[] => countCatalogFamilies(models, { search, filters }),
    [models, search, filters],
  );
  const matches: CatalogModel[] = useMemo(
    (): CatalogModel[] => filterAndSortModels(models, { search, family, sort, filters }),
    [models, search, family, sort, filters],
  );
  const isProviderMissing: boolean = providers !== null && provider === undefined;
  const shownFamilies: readonly CatalogFamilyCount[] =
    isLoading && models.length === 0 ? [{ name: CATALOG_ALL_FAMILIES, count: 0 }] : families;
  const catalogErrorText: string | null =
    failure !== null
      ? providerErrorText(failure)
      : catalog?.error != null
        ? CATALOG_ERROR_TEXT[catalog.error]
        : null;

  function restartList(): void {
    setShownLimit(CATALOG_PAGE_SIZE);
    listRef.current?.scrollTo(0, 0);
  }

  function handleFamilyChange(nextFamily: string): void {
    setFamily(nextFamily);
    restartList();
  }

  function resetFilters(): void {
    setSearch('');
    setFamily(CATALOG_ALL_FAMILIES);
    setFilters(new Set());
    restartList();
  }

  function handleToggleFilter(key: CatalogFilterKey): void {
    setFilters((previous: ReadonlySet<CatalogFilterKey>): ReadonlySet<CatalogFilterKey> => {
      const next = new Set(previous);
      if (next.has(key)) {
        next.delete(key);
      } else {
        next.add(key);
      }
      return next;
    });
    restartList();
  }

  return (
    <Dialog labelledBy={titleId} className="model-catalog-dialog" onClose={onClose}>
      <div className="model-catalog-dialog__head">
        <div className="model-catalog-dialog__heading">
          <h2 id={titleId}>
            {isSettings ? `Standardmodell für ${providerName}` : 'Modell wählen'}
          </h2>
          <span className="model-catalog-dialog__sub">{subtitle}</span>
        </div>
        <button
          type="button"
          className="model-catalog-dialog__iconbtn"
          aria-label="Katalog neu laden"
          title="Katalog neu laden"
          disabled={isLoading || isProviderMissing}
          onClick={refresh}
        >
          <ReloadIcon />
        </button>
        <button
          type="button"
          className="model-catalog-dialog__iconbtn"
          aria-label="Schließen"
          onClick={onClose}
        >
          <CloseIcon />
        </button>
      </div>
      <ModelCatalogFilters
        search={search}
        family={family}
        families={shownFamilies}
        sort={sort}
        filters={filters}
        shownCount={isLoading && models.length === 0 ? 0 : matches.length}
        totalCount={models.length}
        onSearchChange={(value: string): void => {
          setSearch(value);
          restartList();
        }}
        onFamilyChange={handleFamilyChange}
        onSortChange={(nextSort: CatalogSortKey): void => {
          setSort(nextSort);
          restartList();
        }}
        onToggleFilter={handleToggleFilter}
        onReset={resetFilters}
      />
      <div className="model-catalog-dialog__body">
        <div className="model-catalog-dialog__families" role="group" aria-label="Familie">
          {shownFamilies.map((entry: CatalogFamilyCount): ReactElement => (
            <button
              key={entry.name}
              type="button"
              className="model-catalog-dialog__family"
              aria-pressed={entry.name === family}
              onClick={(): void => {
                handleFamilyChange(entry.name);
              }}
            >
              <span>{entry.name}</span>
              <small>{String(entry.count)}</small>
            </button>
          ))}
        </div>
        <div className="model-catalog-dialog__list" ref={listRef}>
          <ModelCatalogList
            models={models}
            matches={matches}
            providerName={providerName}
            defaultModelId={provider?.defaultModelId ?? null}
            selectedModelId={selectedModelId}
            isSettings={isSettings}
            isProviderMissing={isProviderMissing}
            isLoading={isLoading}
            errorText={catalogErrorText}
            hasRevisionMismatch={hasRevisionMismatch}
            stand={stand}
            search={search}
            filterCount={filters.size}
            openModelId={openModelId}
            shownLimit={shownLimit}
            onToggleModel={(modelId: string): void => {
              setOpenModelId(openModelId === modelId ? null : modelId);
            }}
            onChoose={onChoose}
            onShowMore={(): void => {
              setShownLimit(shownLimit + CATALOG_PAGE_SIZE);
            }}
            onRefresh={refresh}
            onReset={resetFilters}
            onClose={onClose}
          />
        </div>
      </div>
      <div className="model-catalog-dialog__foot">
        <details>
          <summary>Zu den Preisen</summary>
          <p>Bei fehlenden Angaben oder mehreren Tarifen wird der Preis als unbekannt angezeigt.</p>
        </details>
      </div>
    </Dialog>
  );
}

function ReloadIcon(): ReactElement {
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
      <path d="M13 8a5 5 0 1 1-1.6-3.7M13 2.5v3h-3" />
    </svg>
  );
}

function CloseIcon(): ReactElement {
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
      <path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
    </svg>
  );
}
