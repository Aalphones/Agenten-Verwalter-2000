import { useMemo } from 'react';
import type { ReactElement } from 'react';
import { CandidateList } from '@/features/vault/candidates/CandidateList';
import { CANDIDATES_TITLE, EMPTY_OPEN } from '@/features/vault/candidates/candidateTexts';
import { LibraryKindMark } from '@/features/vault/LibraryKindMark';
import { findLibraryFile, pathInArtifact } from '@/features/vault/libraryRows';
import type { LibraryEntry } from '@/features/vault/libraryRows';
import { changedText } from '@/features/vault/libraryTexts';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import { useLibraryStore } from '@/stores/library';
import './LibraryOverview.css';

const RECENT_FILES = 8;
const UNSAVED_TEXT = 'Änderungen nur hier im Verwalter — Speichern mit Strg S';
const ORPHAN_TEXT = 'Ungespeichert, aber die Datei steht nicht mehr in der Bibliothek';

interface LibraryOverviewProps {
  tree: VaultTree;
  /** Dateien mit ungespeicherten Änderungen. */
  unsavedPaths: readonly string[];
  onOpenFile: (path: string) => void;
}

function recentEntries(tree: VaultTree): LibraryEntry[] {
  return tree.artifacts
    .flatMap((artifact: VaultTreeArtifact) =>
      artifact.files
        .filter((file: VaultTreeFile) => file.editable)
        .map((file: VaultTreeFile): LibraryEntry => ({ artifact, file })),
    )
    .sort((left: LibraryEntry, right: LibraryEntry) => right.file.modifiedMs - left.file.modifiedMs)
    .slice(0, RECENT_FILES);
}

/** Die rechte Seite ohne offene Datei: Ungespeichertes und die zuletzt geänderten Dateien. */
export function LibraryOverview({
  tree,
  unsavedPaths,
  onOpenFile,
}: LibraryOverviewProps): ReactElement {
  const recent: LibraryEntry[] = useMemo(() => recentEntries(tree), [tree]);
  const candidates: DesignCandidate[] = useLibraryStore((state) => state.candidates);
  const showCandidates = useLibraryStore((state) => state.showCandidates);
  const selectCandidate = useLibraryStore((state) => state.selectCandidate);
  const openCandidates: DesignCandidate[] = useMemo(
    () => candidates.filter((candidate: DesignCandidate) => candidate.status === 'offen'),
    [candidates],
  );
  const now = new Date();

  function renderItem({ artifact, file }: LibraryEntry, description: string): ReactElement {
    return (
      <li key={file.path}>
        <button
          type="button"
          className="library__recent"
          title={file.path}
          onClick={(): void => {
            onOpenFile(file.path);
          }}
        >
          <LibraryKindMark path={file.path} />
          <span className="library__recent-title">
            {artifact.title}
            {artifact.isFolder && (
              <span className="library__recent-inner">
                {' '}
                · {pathInArtifact(artifact, file.path)}
              </span>
            )}
          </span>
          <span className="library__recent-description">{description}</span>
          <span className="library__recent-when">{changedText(file.modifiedMs, now)}</span>
        </button>
      </li>
    );
  }

  // Auch ein Entwurf ohne Datei im Baum muss erreichbar bleiben, sonst ließe er sich nie verwerfen.
  function renderUnsaved(path: string): ReactElement {
    const entry: LibraryEntry | null = findLibraryFile(tree, path);
    if (entry !== null) {
      return renderItem(entry, UNSAVED_TEXT);
    }
    return (
      <li key={path}>
        <button
          type="button"
          className="library__recent"
          title={path}
          onClick={(): void => {
            onOpenFile(path);
          }}
        >
          <LibraryKindMark path={path} />
          <span className="library__recent-title">{path}</span>
          <span className="library__recent-description">{ORPHAN_TEXT}</span>
        </button>
      </li>
    );
  }

  return (
    <div className="library__overview">
      {openCandidates.length > 0 && (
        <>
          <h2 className="library__heading">{CANDIDATES_TITLE}</h2>
          <CandidateList
            candidates={openCandidates}
            emptyText={EMPTY_OPEN}
            onSelect={(id: number): void => {
              showCandidates();
              selectCandidate(id);
            }}
          />
        </>
      )}
      {unsavedPaths.length > 0 && (
        <>
          <h2 className="library__heading">Ungespeichert</h2>
          <ul className="library__recent-list">{unsavedPaths.map(renderUnsaved)}</ul>
        </>
      )}
      <h2 className="library__heading">Zuletzt geändert</h2>
      {recent.length === 0 ? (
        <p className="library__overview-empty">Die Bibliothek ist noch leer.</p>
      ) : (
        <ul className="library__recent-list">
          {recent.map((entry: LibraryEntry) =>
            renderItem(
              entry,
              entry.artifact.description === '' ? entry.file.path : entry.artifact.description,
            ),
          )}
        </ul>
      )}
    </div>
  );
}
