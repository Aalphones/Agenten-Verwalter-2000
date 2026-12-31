import type { ChangeEvent, ReactElement } from 'react';
import { CATALOG_ALL_FAMILIES, CATALOG_FILTERS, CATALOG_SORTS } from '@/lib/modelCatalog';
import type {
  CatalogFamilyCount,
  CatalogFilterKey,
  CatalogFilterOption,
  CatalogSortKey,
  CatalogSortOption,
} from '@/lib/modelCatalog';
import './ModelCatalogFilters.css';

interface ModelCatalogFiltersProps {
  search: string;
  family: string;
  families: readonly CatalogFamilyCount[];
  sort: CatalogSortKey;
  filters: ReadonlySet<CatalogFilterKey>;
  shownCount: number;
  totalCount: number;
  onSearchChange: (value: string) => void;
  onFamilyChange: (family: string) => void;
  onSortChange: (sort: CatalogSortKey) => void;
  onToggleFilter: (key: CatalogFilterKey) => void;
  onReset: () => void;
}

export function ModelCatalogFilters({
  search,
  family,
  families,
  sort,
  filters,
  shownCount,
  totalCount,
  onSearchChange,
  onFamilyChange,
  onSortChange,
  onToggleFilter,
  onReset,
}: ModelCatalogFiltersProps): ReactElement {
  const hasActiveFilter: boolean =
    filters.size > 0 || search.length > 0 || family !== CATALOG_ALL_FAMILIES;

  return (
    <>
      <div className="model-catalog-dialog__tools">
        <input
          className="model-catalog-dialog__input model-catalog-dialog__search"
          type="search"
          data-autofocus
          aria-label="Modelle durchsuchen"
          placeholder="Name, Kennung oder Stichwort, z. B. „qwen code“"
          value={search}
          onChange={(event: ChangeEvent<HTMLInputElement>): void => {
            onSearchChange(event.currentTarget.value);
          }}
        />
        <select
          className="model-catalog-dialog__input model-catalog-dialog__family-select"
          aria-label="Familie"
          value={family}
          onChange={(event: ChangeEvent<HTMLSelectElement>): void => {
            onFamilyChange(event.currentTarget.value);
          }}
        >
          {families.map((entry: CatalogFamilyCount): ReactElement => (
            <option key={entry.name} value={entry.name}>
              {entry.name} ({String(entry.count)})
            </option>
          ))}
        </select>
        <select
          className="model-catalog-dialog__input model-catalog-dialog__sort"
          aria-label="Sortierung"
          value={sort}
          onChange={(event: ChangeEvent<HTMLSelectElement>): void => {
            onSortChange(event.currentTarget.value as CatalogSortKey);
          }}
        >
          {CATALOG_SORTS.map((option: CatalogSortOption): ReactElement => (
            <option key={option.key} value={option.key}>
              {option.label}
            </option>
          ))}
        </select>
      </div>
      <div className="model-catalog-dialog__filters" role="group" aria-label="Filter">
        {CATALOG_FILTERS.map((option: CatalogFilterOption): ReactElement => (
          <button
            key={option.key}
            type="button"
            className="model-catalog-dialog__filter"
            aria-pressed={filters.has(option.key)}
            onClick={(): void => {
              onToggleFilter(option.key);
            }}
          >
            {option.label}
          </button>
        ))}
        {hasActiveFilter && (
          <button type="button" className="model-catalog-dialog__reset" onClick={onReset}>
            Zurücksetzen
          </button>
        )}
        <span className="model-catalog-dialog__count" role="status">
          {String(shownCount)} von {String(totalCount)}
        </span>
      </div>
    </>
  );
}
