import { fileNameOf } from '@/features/vault/libraryPaths';
import { LIBRARY_GROUPS, subgroupLabel, subgroupOrder } from '@/features/vault/vaultGroups';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import type { VaultTreeSection } from '@/lib/bindings/VaultTreeSection';

const GROUP_PREFIX = 'g:';
/** Tiefe der Einträge unter ihrer Untergruppe. */
const ARTIFACT_DEPTH = 1;

export interface LibraryFilter {
  /** Der Text des Suchfelds; passt als Teilstring auf den Pfad. */
  text: string;
  /** Pfad → Zeile der Fundstelle für die Dateien, deren Inhalt passt. */
  contentHits: ReadonlyMap<string, number>;
}

interface RowBase {
  key: string;
  group: string;
  depth: number;
}

export type LibraryRow =
  | (RowBase & { kind: 'group'; label: string; count: number; isOpen: boolean })
  | (RowBase & { kind: 'subgroup'; label: string; count: number; isOpen: boolean })
  | (RowBase & {
      kind: 'artifact';
      path: string;
      label: string;
      title: string;
      count: number;
      isOpen: boolean;
      /** Eine Datei darin hat ungespeicherte Änderungen. */
      isUnsaved: boolean;
    })
  | (RowBase & {
      kind: 'folder';
      path: string;
      label: string;
      count: number;
      isOpen: boolean;
      /** „+“ legt hier eine Datei an; ein Ordner nur zum Gruppieren von Einträgen kann das nicht. */
      canCreate: boolean;
    })
  | (RowBase & {
      kind: 'file';
      path: string;
      label: string;
      /** Die Datei ist selbst der Eintrag und heißt nach seinem Titel. */
      isArtifact: boolean;
      /** Zeile der Fundstelle, wenn die Datei nur über ihren Inhalt passt; sonst `null`. */
      textHitLine: number | null;
      isSelected: boolean;
      isUnsaved: boolean;
      /** Gerade angelegt und noch nie gespeichert. */
      isNew: boolean;
      /** Zahl der `## `-Überschriften, die darunter als Zeilen stehen können (0: keine). */
      sectionCount: number;
      isOpen: boolean;
    })
  | (RowBase & { kind: 'section'; path: string; line: number; label: string });

/** `true`/`false`: aufgeklappt oder zugeklappt; `null`: die Zeile hat nichts darunter. */
export function expandStateOf(row: LibraryRow): boolean | null {
  if (row.kind === 'section') {
    return null;
  }
  if (row.kind === 'file') {
    return row.sectionCount > 0 ? row.isOpen : null;
  }
  return row.isOpen;
}

/** Was einzelne Dateien im Baum kennzeichnet. */
export interface LibraryMarks {
  unsaved: ReadonlySet<string>;
  created: ReadonlySet<string>;
}

/** Ohne eigene Wahl sind nur die Gruppen aufgeklappt. */
export function isLibraryExpanded(expanded: Record<string, boolean>, key: string): boolean {
  return expanded[key] ?? key.startsWith(GROUP_PREFIX);
}

export function fileRowKey(path: string): string {
  return `f:${path}`;
}

function groupKey(group: string): string {
  return `${GROUP_PREFIX}${group}`;
}

function subgroupKey(group: string, subgroup: string): string {
  return `s:${group}/${subgroup}`;
}

function artifactKey(path: string): string {
  return `a:${path}`;
}

function folderKey(path: string): string {
  return `d:${path}`;
}

/** Die Zeile, die die Abschnitte einer Datei auf- und zuklappt. */
export function fileOpenKey(path: string): string {
  return `x:${path}`;
}

/** Der Ordner, in dem der Eintrag unterhalb seiner Untergruppe liegt (etwa `_vault/design/bauteile`);
 *  `null` bei Einträgen direkt in der Untergruppe und bei Untergruppen, die kein Ordner sind. */
function subgroupFolderOf(artifact: VaultTreeArtifact): string | null {
  const parts: string[] = artifact.path.split('/');
  const at: number = artifact.subgroup === '' ? -1 : parts.indexOf(artifact.subgroup);
  if (at < 0 || at >= parts.length - 2) {
    return null;
  }
  return parts.slice(0, at + 2).join('/');
}

export interface LibraryEntry {
  artifact: VaultTreeArtifact;
  file: VaultTreeFile;
}

export function findLibraryFile(tree: VaultTree, path: string): LibraryEntry | null {
  for (const artifact of tree.artifacts) {
    const file: VaultTreeFile | undefined = artifact.files.find(
      (candidate: VaultTreeFile) => candidate.path === path,
    );
    if (file !== undefined) {
      return { artifact, file };
    }
  }
  return null;
}

/** Der Pfad einer Datei innerhalb ihres Ordner-Eintrags. */
export function pathInArtifact(artifact: VaultTreeArtifact, path: string): string {
  return path.slice(artifact.path.length + 1);
}

/** Die Zeilen, die offen sein müssen, damit die Datei im Baum zu sehen ist. */
export function revealKeys(tree: VaultTree, path: string): string[] {
  const entry: LibraryEntry | null = findLibraryFile(tree, path);
  return entry === null ? [] : revealKeysOf(entry);
}

export function revealKeysOf({ artifact, file }: LibraryEntry): string[] {
  const keys: string[] = [groupKey(artifact.group), subgroupKey(artifact.group, artifact.subgroup)];
  const subgroupFolder: string | null = subgroupFolderOf(artifact);
  if (subgroupFolder !== null) {
    keys.push(folderKey(subgroupFolder));
  }
  if (file.sections.length > 0) {
    keys.push(fileOpenKey(file.path));
  }
  if (!artifact.isFolder) {
    return keys;
  }
  keys.push(artifactKey(artifact.path));
  const folders: string[] = pathInArtifact(artifact, file.path).split('/').slice(0, -1);
  let folder: string = artifact.path;
  for (const name of folders) {
    folder = `${folder}/${name}`;
    keys.push(folderKey(folder));
  }
  return keys;
}

interface BuildContext {
  rows: LibraryRow[];
  expanded: Record<string, boolean>;
  /** Beim Suchen sind alle Treffer aufgeklappt. */
  isSearching: boolean;
  needle: string;
  contentHits: ReadonlyMap<string, number>;
  openPath: string | null;
  marks: LibraryMarks;
  /** Pfad → `## `-Überschriften der Dateien mit lebenden Beispielen. */
  sections: ReadonlyMap<string, readonly VaultTreeSection[]>;
}

function isRowOpen(context: BuildContext, key: string): boolean {
  return context.isSearching || isLibraryExpanded(context.expanded, key);
}

function matchesName(context: BuildContext, path: string): boolean {
  return path.toLowerCase().includes(context.needle);
}

/** Der Eintrag mit den Dateien, die zur Suche passen; `null`, wenn keine passt. */
function matching(context: BuildContext, artifact: VaultTreeArtifact): VaultTreeArtifact | null {
  if (!context.isSearching) {
    return artifact;
  }
  const files: VaultTreeFile[] = artifact.files.filter(
    (file: VaultTreeFile) =>
      matchesName(context, file.path) ||
      context.contentHits.has(file.path) ||
      matchingSections(context, file.path).length > 0,
  );
  return files.length === 0 ? null : { ...artifact, files };
}

/** Die Überschriften der Datei, deren Titel zur Suche passt. */
function matchingSections(context: BuildContext, path: string): readonly VaultTreeSection[] {
  return (context.sections.get(path) ?? []).filter((section: VaultTreeSection) =>
    section.title.toLowerCase().includes(context.needle),
  );
}

function pushFile(
  context: BuildContext,
  group: string,
  depth: number,
  path: string,
  label: string,
  isArtifact: boolean,
): void {
  const isTextOnly: boolean = context.isSearching && !matchesName(context, path);
  const sections: readonly VaultTreeSection[] = context.sections.get(path) ?? [];
  const openKey: string = fileOpenKey(path);
  const isOpen: boolean = isRowOpen(context, openKey);
  context.rows.push({
    kind: 'file',
    key: fileRowKey(path),
    group,
    depth,
    path,
    label,
    isArtifact,
    textHitLine: isTextOnly ? (context.contentHits.get(path) ?? null) : null,
    isSelected: path === context.openPath,
    isUnsaved: context.marks.unsaved.has(path),
    isNew: context.marks.created.has(path),
    sectionCount: sections.length,
    isOpen,
  });
  if (!isOpen) {
    return;
  }
  // Beim Suchen nur die passenden, es sei denn, schon der Dateiname passt.
  const shown: readonly VaultTreeSection[] =
    context.isSearching && !matchesName(context, path) ? matchingSections(context, path) : sections;
  for (const section of shown) {
    context.rows.push({
      kind: 'section',
      key: `${openKey}:${String(section.line)}`,
      group,
      depth: depth + 1,
      path,
      line: section.line,
      label: section.title,
    });
  }
}

/** Unterordner (alphabetisch) vor Dateien (alphabetisch). `paths` liegen alle unter `prefix`. */
function pushFolder(
  context: BuildContext,
  group: string,
  depth: number,
  prefix: string,
  paths: readonly string[],
): void {
  const folders = new Map<string, string[]>();
  const loose: string[] = [];
  for (const path of paths) {
    const rest: string = path.slice(prefix.length + 1);
    const slash: number = rest.indexOf('/');
    if (slash < 0) {
      loose.push(path);
      continue;
    }
    const name: string = rest.slice(0, slash);
    const inside: string[] = folders.get(name) ?? [];
    inside.push(path);
    folders.set(name, inside);
  }
  const names: string[] = [...folders.keys()].sort((left: string, right: string) =>
    left.localeCompare(right, 'de'),
  );
  for (const name of names) {
    const inside: string[] = folders.get(name) ?? [];
    const folder = `${prefix}/${name}`;
    const key: string = folderKey(folder);
    const isOpen: boolean = isRowOpen(context, key);
    context.rows.push({
      kind: 'folder',
      key,
      group,
      depth,
      path: folder,
      label: name,
      count: inside.length,
      isOpen,
      canCreate: true,
    });
    if (isOpen) {
      pushFolder(context, group, depth + 1, folder, inside);
    }
  }
  loose.sort((left: string, right: string) => left.localeCompare(right, 'de'));
  for (const path of loose) {
    pushFile(context, group, depth, path, fileNameOf(path), false);
  }
}

function pushArtifact(context: BuildContext, artifact: VaultTreeArtifact, depth: number): void {
  if (!artifact.isFolder) {
    for (const file of artifact.files) {
      pushFile(context, artifact.group, depth, file.path, artifact.title, true);
    }
    return;
  }
  const key: string = artifactKey(artifact.path);
  const isOpen: boolean = isRowOpen(context, key);
  context.rows.push({
    kind: 'artifact',
    key,
    group: artifact.group,
    depth,
    path: artifact.path,
    label: artifact.title,
    title: artifact.description === '' ? artifact.path : artifact.description,
    count: artifact.files.length,
    isOpen,
    isUnsaved: artifact.files.some((file: VaultTreeFile) => context.marks.unsaved.has(file.path)),
  });
  if (isOpen) {
    pushFolder(
      context,
      artifact.group,
      depth + 1,
      artifact.path,
      artifact.files.map((file: VaultTreeFile) => file.path),
    );
  }
}

function pushSubgroups(
  context: BuildContext,
  group: string,
  artifacts: readonly VaultTreeArtifact[],
): void {
  const subgroups: string[] = [
    ...new Set(artifacts.map((artifact: VaultTreeArtifact) => artifact.subgroup)),
  ];
  for (const subgroup of subgroupOrder(group, subgroups)) {
    const entries: VaultTreeArtifact[] = artifacts
      .filter((artifact: VaultTreeArtifact) => artifact.subgroup === subgroup)
      .sort((left: VaultTreeArtifact, right: VaultTreeArtifact) =>
        left.title.localeCompare(right.title, 'de'),
      );
    const key: string = subgroupKey(group, subgroup);
    const isOpen: boolean = isRowOpen(context, key);
    context.rows.push({
      kind: 'subgroup',
      key,
      group,
      depth: 0,
      label: subgroupLabel(group, subgroup),
      count: entries.length,
      isOpen,
    });
    if (isOpen) {
      pushEntries(context, group, entries);
    }
  }
}

/** Die Einträge einer Untergruppe: erst die direkt darin, dann je Ordner unterhalb eine
 *  aufklappbare Zeile mit ihren Einträgen. */
function pushEntries(
  context: BuildContext,
  group: string,
  entries: readonly VaultTreeArtifact[],
): void {
  const folders = new Map<string, VaultTreeArtifact[]>();
  for (const artifact of entries) {
    const folder: string | null = subgroupFolderOf(artifact);
    if (folder === null) {
      pushArtifact(context, artifact, ARTIFACT_DEPTH);
      continue;
    }
    folders.set(folder, [...(folders.get(folder) ?? []), artifact]);
  }
  const paths: string[] = [...folders.keys()].sort((left: string, right: string) =>
    left.localeCompare(right, 'de'),
  );
  for (const path of paths) {
    const inside: VaultTreeArtifact[] = folders.get(path) ?? [];
    const key: string = folderKey(path);
    const isOpen: boolean = isRowOpen(context, key);
    context.rows.push({
      kind: 'folder',
      key,
      group,
      depth: ARTIFACT_DEPTH,
      path,
      label: fileNameOf(path),
      count: inside.length,
      isOpen,
      canCreate: false,
    });
    if (isOpen) {
      for (const artifact of inside) {
        pushArtifact(context, artifact, ARTIFACT_DEPTH + 1);
      }
    }
  }
}

/** Die sichtbaren Zeilen des Baums in der Reihenfolge der Anzeige. Gruppen und Untergruppen ohne
 *  (passende) Einträge fehlen. */
export function buildLibraryRows(
  tree: VaultTree,
  expanded: Record<string, boolean>,
  filter: LibraryFilter,
  openPath: string | null,
  marks: LibraryMarks,
): LibraryRow[] {
  const needle: string = filter.text.trim().toLowerCase();
  const context: BuildContext = {
    rows: [],
    expanded,
    isSearching: needle !== '',
    needle,
    contentHits: filter.contentHits,
    openPath,
    marks,
    sections: new Map(
      tree.artifacts.flatMap((artifact: VaultTreeArtifact) =>
        artifact.files
          .filter((file: VaultTreeFile) => file.sections.length > 0)
          .map((file: VaultTreeFile): [string, readonly VaultTreeSection[]] => [
            file.path,
            file.sections,
          ]),
      ),
    ),
  };
  for (const definition of LIBRARY_GROUPS) {
    const artifacts: VaultTreeArtifact[] = tree.artifacts
      .filter((artifact: VaultTreeArtifact) => artifact.group === definition.id)
      .flatMap((artifact: VaultTreeArtifact) => matching(context, artifact) ?? []);
    if (artifacts.length === 0) {
      continue;
    }
    const key: string = groupKey(definition.id);
    const isOpen: boolean = isRowOpen(context, key);
    context.rows.push({
      kind: 'group',
      key,
      group: definition.id,
      depth: 0,
      label: definition.label,
      count: artifacts.length,
      isOpen,
    });
    if (isOpen) {
      pushSubgroups(context, definition.id, artifacts);
    }
  }
  return context.rows;
}
