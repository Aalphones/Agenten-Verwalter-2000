import type { CatalogError } from '@/lib/bindings/CatalogError';
import type { CatalogModel } from '@/lib/bindings/CatalogModel';
import { effortLabel } from '@/lib/labels';

export const CATALOG_PAGE_SIZE = 40;
export const CATALOG_ALL_FAMILIES = 'Alle';
export const CATALOG_OTHER_FAMILY = 'Weitere';

const FAMILY_PREFIXES: readonly (readonly [string, string])[] = [
  ['claude', 'Claude'],
  ['openai', 'GPT'],
  ['gemini', 'Gemini'],
  ['google', 'Gemma'],
  ['grok', 'Grok'],
  ['deepseek', 'DeepSeek'],
  ['qwen', 'Qwen'],
  ['zai-org', 'GLM'],
  ['z-ai', 'GLM'],
  ['glm', 'GLM'],
  ['kimi', 'Kimi'],
  ['llama', 'Llama'],
  ['mistral', 'Mistral'],
  ['minimax', 'MiniMax'],
];

export const CATALOG_FILTER_KEYS = [
  'private',
  'vision',
  'code',
  'effort',
  'uncensored',
  'big',
] as const;
export type CatalogFilterKey = (typeof CATALOG_FILTER_KEYS)[number];

export interface CatalogFilterOption {
  readonly key: CatalogFilterKey;
  readonly label: string;
}

export const CATALOG_FILTERS: readonly CatalogFilterOption[] = [
  { key: 'private', label: 'Privat (ohne Speicherung)' },
  { key: 'vision', label: 'Bilder' },
  { key: 'code', label: 'Für Code' },
  { key: 'effort', label: 'Denkaufwand wählbar' },
  { key: 'uncensored', label: 'Unzensiert' },
  { key: 'big', label: 'ab 200 k Kontext' },
];

export const CATALOG_SORT_KEYS = ['new', 'cheap', 'ctx', 'name'] as const;
export type CatalogSortKey = (typeof CATALOG_SORT_KEYS)[number];

export interface CatalogSortOption {
  readonly key: CatalogSortKey;
  readonly label: string;
}

export const CATALOG_SORTS: readonly CatalogSortOption[] = [
  { key: 'new', label: 'Neueste zuerst' },
  { key: 'cheap', label: 'Günstigste zuerst' },
  { key: 'ctx', label: 'Größter Kontext' },
  { key: 'name', label: 'Name A–Z' },
];

export const CATALOG_ERROR_TEXT: Record<CatalogError, string> = {
  missingKey: 'Der API-Schlüssel fehlt.',
  keyRead: 'Der API-Schlüssel konnte nicht gelesen werden.',
  network: 'Der Anbieter konnte nicht rechtzeitig erreicht werden.',
  http: 'Der Anbieter hat den Katalogabruf abgelehnt.',
  schema: 'Der Anbieter hat einen unlesbaren oder zu großen Katalog geliefert.',
  previousRefreshFailed: 'Der letzte Katalogabruf ist fehlgeschlagen.',
};

export interface CatalogQuery {
  readonly search: string;
  readonly family: string;
  readonly sort: CatalogSortKey;
  readonly filters: ReadonlySet<CatalogFilterKey>;
}

export interface CatalogFamilyCount {
  readonly name: string;
  readonly count: number;
}

const STAND_FORMATTER = new Intl.DateTimeFormat('de-DE', {
  dateStyle: 'short',
  timeStyle: 'short',
});
const INTEGER_FORMATTER = new Intl.NumberFormat('de-DE');

export function modelDisplayName(model: Readonly<CatalogModel>): string {
  return model.name ?? model.id;
}

export function isCatalogModelUsable(model: Readonly<CatalogModel>): boolean {
  return !model.offline && model.tools !== false;
}

export function isCatalogModelUncensored(model: Readonly<CatalogModel>): boolean {
  return model.uncensored || model.id.toLowerCase().includes('uncensored');
}

export function modelFamily(modelId: string): string {
  const plain: string = (modelId.startsWith('e2ee-') ? modelId.slice(5) : modelId).toLowerCase();
  const match: readonly [string, string] | undefined = FAMILY_PREFIXES.find(
    ([prefix]: readonly [string, string]): boolean => plain.startsWith(prefix),
  );
  return match === undefined ? CATALOG_OTHER_FAMILY : match[1];
}

export function parseUsdPrice(value: string | null): number | null {
  if (value === null) {
    return null;
  }
  const trimmed: string = value.trim();
  if (trimmed === '') {
    return null;
  }
  const parsed: number = Number(trimmed);
  if (!Number.isFinite(parsed) || parsed < 0) {
    return null;
  }
  return parsed;
}

export function totalUsdPrice(model: Readonly<CatalogModel>): number | null {
  const inputPrice: number | null = parseUsdPrice(model.inputUsdPerMillion);
  const outputPrice: number | null = parseUsdPrice(model.outputUsdPerMillion);
  if (inputPrice === null || outputPrice === null) {
    return null;
  }
  return inputPrice + outputPrice;
}

export function formatUsdPrice(value: string | null): string {
  const parsed: number | null = parseUsdPrice(value);
  if (parsed === null) {
    return '–';
  }
  const maximumFractionDigits: number = parsed > 0 && parsed < 0.01 ? 4 : 2;
  return parsed.toLocaleString('de-DE', {
    minimumFractionDigits: 2,
    maximumFractionDigits,
  });
}

export function formatContextTokens(tokens: number | null): string {
  if (tokens === null || tokens <= 0) {
    return 'unbekannt';
  }
  if (tokens >= 1_000_000) {
    return `${(tokens / 1_000_000).toLocaleString('de-DE', { maximumFractionDigits: 1 })} M`;
  }
  if (tokens >= 1_000) {
    return `${String(Math.round(tokens / 1_000))} k`;
  }
  return INTEGER_FORMATTER.format(tokens);
}

export function formatMaxOutput(tokens: number | null): string {
  if (tokens === null || tokens <= 0) {
    return 'unbekannt';
  }
  return `${INTEGER_FORMATTER.format(tokens)} Token`;
}

export function formatCatalogStand(fetchedAt: string | null): string | null {
  if (fetchedAt === null) {
    return null;
  }
  const parsed: Date = new Date(fetchedAt);
  if (Number.isNaN(parsed.getTime())) {
    return null;
  }
  return STAND_FORMATTER.format(parsed);
}

export function formatModelHint(model: Readonly<CatalogModel>): string {
  const parts: string[] = [];
  if (model.offline) {
    parts.push('Offline');
  }
  if (model.tools === false) {
    parts.push('ohne Werkzeuge');
  }
  parts.push(`${formatContextTokens(model.contextTokens)} Kontext`);
  parts.push(
    `${formatUsdPrice(model.inputUsdPerMillion)} / ${formatUsdPrice(model.outputUsdPerMillion)} $`,
  );
  if (model.vision === true) {
    parts.push('Bilder');
  }
  return parts.join(' · ');
}

export function formatModelEfforts(model: Readonly<CatalogModel>): string {
  const efforts = model.reasoningEfforts ?? [];
  if (efforts.length === 0) {
    return 'keine Stufen';
  }
  return efforts.map((effort) => effortLabel(effort)).join(', ');
}

export function matchesCatalogFilter(
  model: Readonly<CatalogModel>,
  key: CatalogFilterKey,
): boolean {
  switch (key) {
    case 'private':
      return model.privacy === 'private';
    case 'vision':
      return model.vision === true;
    case 'code':
      return model.code;
    case 'effort':
      return (model.reasoningEfforts?.length ?? 0) > 0;
    case 'uncensored':
      return isCatalogModelUncensored(model);
    case 'big':
      return (model.contextTokens ?? 0) >= 200_000;
  }
}

function matchesSearchAndFilters(
  model: Readonly<CatalogModel>,
  words: readonly string[],
  filters: ReadonlySet<CatalogFilterKey>,
): boolean {
  if (words.length > 0) {
    const haystack: string =
      `${model.name ?? ''} ${model.id} ${model.description ?? ''}`.toLocaleLowerCase('de-DE');
    if (!words.every((word: string): boolean => haystack.includes(word))) {
      return false;
    }
  }
  for (const filterKey of filters) {
    if (!matchesCatalogFilter(model, filterKey)) {
      return false;
    }
  }
  return true;
}

function compareByName(first: Readonly<CatalogModel>, second: Readonly<CatalogModel>): number {
  return modelDisplayName(first).localeCompare(modelDisplayName(second), 'de-DE');
}

export function compareCatalogModels(
  first: Readonly<CatalogModel>,
  second: Readonly<CatalogModel>,
  sort: CatalogSortKey,
): number {
  switch (sort) {
    case 'new': {
      const diff: number = (second.created ?? 0) - (first.created ?? 0);
      return diff !== 0 ? diff : compareByName(first, second);
    }
    case 'cheap': {
      const firstPrice: number | null = totalUsdPrice(first);
      const secondPrice: number | null = totalUsdPrice(second);
      if (firstPrice === null && secondPrice === null) {
        return compareByName(first, second);
      }
      if (firstPrice === null) {
        return 1;
      }
      if (secondPrice === null) {
        return -1;
      }
      const diff: number = firstPrice - secondPrice;
      return diff !== 0 ? diff : compareByName(first, second);
    }
    case 'ctx': {
      const diff: number = (second.contextTokens ?? 0) - (first.contextTokens ?? 0);
      return diff !== 0 ? diff : compareByName(first, second);
    }
    case 'name':
      return compareByName(first, second);
  }
}

export function filterAndSortModels(
  models: readonly CatalogModel[],
  query: Readonly<CatalogQuery>,
): CatalogModel[] {
  const words: string[] = query.search
    .toLocaleLowerCase('de-DE')
    .trim()
    .split(/\s+/)
    .filter((word: string): boolean => word.length > 0);
  return models
    .filter(
      (model: CatalogModel): boolean =>
        matchesSearchAndFilters(model, words, query.filters) &&
        (query.family === CATALOG_ALL_FAMILIES || modelFamily(model.id) === query.family),
    )
    .sort((first: CatalogModel, second: CatalogModel): number =>
      compareCatalogModels(first, second, query.sort),
    );
}

export function countCatalogFamilies(
  models: readonly CatalogModel[],
  query: Readonly<Pick<CatalogQuery, 'search' | 'filters'>>,
): CatalogFamilyCount[] {
  const words: string[] = query.search
    .toLocaleLowerCase('de-DE')
    .trim()
    .split(/\s+/)
    .filter((word: string): boolean => word.length > 0);
  const allFamilies = new Set<string>();
  const counts = new Map<string, number>();
  let totalMatching = 0;

  for (const model of models) {
    const family: string = modelFamily(model.id);
    allFamilies.add(family);
    if (matchesSearchAndFilters(model, words, query.filters)) {
      totalMatching += 1;
      counts.set(family, (counts.get(family) ?? 0) + 1);
    }
  }

  const orderedNames: string[] = Array.from(allFamilies).sort(
    (first: string, second: string): number => {
      const firstOther: number = first === CATALOG_OTHER_FAMILY ? 1 : 0;
      const secondOther: number = second === CATALOG_OTHER_FAMILY ? 1 : 0;
      if (firstOther !== secondOther) {
        return firstOther - secondOther;
      }
      return first.localeCompare(second, 'de-DE');
    },
  );

  return [
    { name: CATALOG_ALL_FAMILIES, count: totalMatching },
    ...orderedNames.map((name: string): CatalogFamilyCount => ({
      name,
      count: counts.get(name) ?? 0,
    })),
  ];
}
