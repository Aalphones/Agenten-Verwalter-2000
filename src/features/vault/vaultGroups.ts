type SubgroupDefinition = readonly [id: string, label: string];

/** Gruppen der Bibliothek in der Reihenfolge des Baums; die Untergruppen des Wissens sind die
 *  Ordner unter `_vault/` und kommen aus dem Index. */
export const LIBRARY_GROUPS = [
  {
    id: 'anweisungen',
    label: 'Anweisungen',
    subs: [
      ['grundregeln', 'Grundregeln'],
      ['ausgabestile', 'Ausgabestile'],
      ['gedaechtnis', 'Gedächtnis'],
    ],
  },
  {
    id: 'skills',
    label: 'Skills',
    subs: [
      ['arbeitsweise', 'Arbeitsweise'],
      ['sprachen', 'Sprachen'],
      ['frameworks', 'Frameworks'],
      ['werkzeuge', 'Werkzeuge'],
      ['befehle', 'Befehle'],
    ],
  },
  { id: 'wissen', label: 'Wissen', subs: [] },
] as const;

const KNOWLEDGE_GROUP = 'wissen';
const ROOT_LABEL = 'Hauptordner';

export function groupLabel(group: string): string {
  return LIBRARY_GROUPS.find((entry) => entry.id === group)?.label ?? group;
}

/** Label der Untergruppe; im Wissen der Ordnername, leer = „Hauptordner“. */
export function subgroupLabel(group: string, subgroup: string): string {
  if (group === KNOWLEDGE_GROUP) {
    return subgroup === '' ? ROOT_LABEL : subgroup;
  }
  const definitions: readonly SubgroupDefinition[] =
    LIBRARY_GROUPS.find((entry) => entry.id === group)?.subs ?? [];
  return definitions.find((entry: SubgroupDefinition) => entry[0] === subgroup)?.[1] ?? subgroup;
}

function compareKnowledgeFolders(left: string, right: string): number {
  if (left === right) {
    return 0;
  }
  if (left === '') {
    return 1;
  }
  if (right === '') {
    return -1;
  }
  return left.localeCompare(right, 'de');
}

/** Die Untergruppen in der Reihenfolge von `LIBRARY_GROUPS`; im Wissen alphabetisch, der Hauptordner zuletzt. */
export function subgroupOrder(group: string, subgroups: string[]): string[] {
  if (group === KNOWLEDGE_GROUP) {
    return [...subgroups].sort(compareKnowledgeFolders);
  }
  const definitions: readonly SubgroupDefinition[] =
    LIBRARY_GROUPS.find((entry) => entry.id === group)?.subs ?? [];
  const known: string[] = definitions
    .map((entry: SubgroupDefinition) => entry[0])
    .filter((id: string) => subgroups.includes(id));
  const unknown: string[] = subgroups
    .filter((id: string) => !known.includes(id))
    .sort((left: string, right: string) => left.localeCompare(right, 'de'));
  return [...known, ...unknown];
}
