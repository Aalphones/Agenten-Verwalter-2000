import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import type { LibraryPendingFile } from '@/stores/library';

function withoutFiles(
  artifacts: readonly VaultTreeArtifact[],
  deleted: ReadonlySet<string>,
): VaultTreeArtifact[] {
  return artifacts.flatMap((artifact: VaultTreeArtifact) => {
    const files: VaultTreeFile[] = artifact.files.filter(
      (file: VaultTreeFile) => !deleted.has(file.path),
    );
    if (files.length === artifact.files.length) {
      return [artifact];
    }
    return files.length === 0 ? [] : [{ ...artifact, files }];
  });
}

function withFile(
  artifacts: readonly VaultTreeArtifact[],
  { artifact, file }: LibraryPendingFile,
): VaultTreeArtifact[] {
  const target: VaultTreeArtifact | undefined = artifacts.find(
    (candidate: VaultTreeArtifact) => candidate.path === artifact.path,
  );
  if (target === undefined) {
    return [...artifacts, { ...artifact, files: [file] }];
  }
  if (target.files.some((existing: VaultTreeFile) => existing.path === file.path)) {
    return [...artifacts];
  }
  return artifacts.map((candidate: VaultTreeArtifact) =>
    candidate === target ? { ...target, files: [...target.files, file] } : candidate,
  );
}

/** Der Baum aus dem Index, ergänzt um das, was der Bereich gerade angelegt, zurückgeholt oder
 *  gelöscht hat und der Abgleich noch nicht nachgeliefert hat. */
export function withPendingChanges(
  tree: VaultTree,
  added: readonly LibraryPendingFile[],
  deleted: readonly string[],
): VaultTree {
  if (added.length === 0 && deleted.length === 0) {
    return tree;
  }
  let artifacts: VaultTreeArtifact[] = withoutFiles(tree.artifacts, new Set(deleted));
  for (const pending of added) {
    artifacts = withFile(artifacts, pending);
  }
  return { ...tree, artifacts };
}

/** Der Ordner-Eintrag, in dem `folder` liegt; bei verschachtelten der innerste. */
export function folderArtifactOf(tree: VaultTree, folder: string): VaultTreeArtifact | null {
  let found: VaultTreeArtifact | null = null;
  for (const artifact of tree.artifacts) {
    const contains: boolean =
      artifact.isFolder && (folder === artifact.path || folder.startsWith(`${artifact.path}/`));
    if (contains && artifact.path.length > (found?.path.length ?? -1)) {
      found = artifact;
    }
  }
  return found;
}
