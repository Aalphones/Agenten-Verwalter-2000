import { useEffect, useMemo, useState } from 'react';
import type { ReactElement } from 'react';
import { useShallow } from 'zustand/react/shallow';
import { openCountText } from '@/features/vault/candidates/candidateTexts';
import { CandidatesPane } from '@/features/vault/candidates/CandidatesPane';
import { LibraryFileView } from '@/features/vault/LibraryFileView';
import { LibraryMissingFile } from '@/features/vault/LibraryMissingFile';
import { LibraryNewFileDialog } from '@/features/vault/LibraryNewFileDialog';
import { LibraryOverview } from '@/features/vault/LibraryOverview';
import { folderArtifactOf, withPendingChanges } from '@/features/vault/libraryPending';
import { deleteLibraryFile } from '@/features/vault/libraryRemove';
import { buildLibraryRows, findLibraryFile, revealKeys } from '@/features/vault/libraryRows';
import type { LibraryEntry, LibraryRow } from '@/features/vault/libraryRows';
import { LibraryToolbar } from '@/features/vault/LibraryToolbar';
import { LibraryTree } from '@/features/vault/LibraryTree';
import { LibraryUndoBar } from '@/features/vault/LibraryUndoBar';
import { useLibrarySearch } from '@/features/vault/useLibrarySearch';
import type { LibrarySearch } from '@/features/vault/useLibrarySearch';
import { useLibraryTree } from '@/features/vault/useLibraryTree';
import { useVaultStatus } from '@/features/vault/useVaultStatus';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import { useLibraryStore } from '@/stores/library';
import type { LibraryPane, LibraryPendingFile } from '@/stores/library';
import { useSessionsStore } from '@/stores/sessions';
import './LibraryView.css';

/** Tiefe und Breite (Prozent) der Platzhalter-Zeilen, solange der Index lädt. */
const SKELETON_ROWS: readonly (readonly [depth: number, width: number])[] = [
  [0, 50],
  [1, 70],
  [1, 62],
  [2, 76],
  [2, 54],
  [2, 68],
  [1, 80],
  [0, 46],
  [1, 72],
  [1, 58],
];

/** Der Bereich „Bibliothek“ im Hauptfenster: links der Baum, rechts Übersicht oder Datei. */
export function LibraryView(): ReactElement {
  const { status, error: statusError } = useVaultStatus();
  const { tree: indexTree, error: treeError, reload } = useLibraryTree();
  const pendingNew: LibraryPendingFile[] = useLibraryStore((state) => state.pendingNew);
  const pendingDeleted: string[] = useLibraryStore((state) => state.pendingDeleted);
  const createdPaths: string[] = useLibraryStore((state) => state.createdPaths);
  const reconcilePending = useLibraryStore((state) => state.reconcilePending);
  const clearRemoval = useLibraryStore((state) => state.clearRemoval);
  const [newFile, setNewFile] = useState<{ artifact: VaultTreeArtifact; folder: string } | null>(
    null,
  );
  const tree: VaultTree | null = useMemo(
    () => (indexTree === null ? null : withPendingChanges(indexTree, pendingNew, pendingDeleted)),
    [indexTree, pendingNew, pendingDeleted],
  );

  // Erst nach dem Anzeigen des neuen Index-Baums: früher fehlte eine angelegte Datei für ein Bild
  // lang, und der Editor hinge sich aus.
  useEffect(() => {
    if (indexTree !== null) {
      reconcilePending(indexTree);
    }
  }, [indexTree, reconcilePending]);

  // Die Lösch-Leiste endet mit dem Verlassen des Bereichs.
  useEffect(() => clearRemoval, [clearRemoval]);
  const openSettings = useSessionsStore((state) => state.openSettings);
  const openPath: string | null = useLibraryStore((state) => state.openPath);
  const pane: LibraryPane = useLibraryStore((state) => state.pane);
  const expanded: Record<string, boolean> = useLibraryStore((state) => state.expanded);
  const filter: string = useLibraryStore((state) => state.filter);
  const openLibraryFile = useLibraryStore((state) => state.openLibraryFile);
  const openLibrarySection = useLibraryStore((state) => state.openLibrarySection);
  const candidatesOpen: boolean = useLibraryStore((state) => state.candidatesOpen);
  const openCandidateCount: number = useLibraryStore(
    (state) => state.candidates.filter((candidate) => candidate.status === 'offen').length,
  );
  const showCandidates = useLibraryStore((state) => state.showCandidates);
  const showOverview = useLibraryStore((state) => state.showOverview);
  const showTree = useLibraryStore((state) => state.showTree);
  const toggle = useLibraryStore((state) => state.toggle);
  const expand = useLibraryStore((state) => state.expand);
  // Nur die Pfade: Tippen ändert den Text eines Entwurfs und soll den Bereich nicht neu zeichnen.
  const unsavedPaths: string[] = useLibraryStore(useShallow((state) => Object.keys(state.drafts)));
  const search: LibrarySearch = useLibrarySearch(filter, String(status?.scannedAt ?? ''));

  const rows: LibraryRow[] = useMemo(
    () =>
      tree === null
        ? []
        : buildLibraryRows(
            tree,
            expanded,
            { text: filter, contentHits: search.contentHits },
            openPath,
            { unsaved: new Set(unsavedPaths), created: new Set(createdPaths) },
          ),
    [tree, expanded, filter, search.contentHits, openPath, unsavedPaths, createdPaths],
  );

  const isScanning: boolean = status?.state === 'scanning' || search.isScanning;
  // Beim ersten Einlesen ist der Baum noch leer, obwohl die Bibliothek Dateien hat.
  const isTreeLoading: boolean =
    treeError === null && (tree === null || (isScanning && tree.artifacts.length === 0));

  function openFile(path: string, line: number | null): void {
    if (tree !== null) {
      expand(revealKeys(tree, path));
    }
    openLibraryFile(path, line ?? undefined);
  }

  function openSection(path: string, line: number): void {
    openLibrarySection(path, line);
  }

  function showNewFileDialog(folder: string): void {
    const artifact: VaultTreeArtifact | null =
      tree === null ? null : folderArtifactOf(tree, folder);
    if (artifact !== null) {
      setNewFile({ artifact, folder });
    }
  }

  function deleteFile(path: string): void {
    const entry: LibraryEntry | null = tree === null ? null : findLibraryFile(tree, path);
    if (entry !== null) {
      deleteLibraryFile(entry);
    }
  }

  function renderNewFileDialog(loaded: VaultTree): ReactElement | null {
    if (newFile === null) {
      return null;
    }
    return (
      <LibraryNewFileDialog
        artifact={newFile.artifact}
        folder={newFile.folder}
        existingPaths={loaded.artifacts.flatMap((artifact: VaultTreeArtifact) =>
          artifact.files.map((file: VaultTreeFile) => file.path),
        )}
        onClose={(): void => {
          setNewFile(null);
        }}
      />
    );
  }

  function renderTreeBody(loaded: VaultTree | null): ReactElement {
    if (isTreeLoading || loaded === null) {
      return (
        <div className="library__skeletons" role="status" aria-label="Index wird aufgebaut">
          {SKELETON_ROWS.map(([depth, width]: readonly [number, number], index: number) => (
            <div
              key={index}
              className="library__skeleton"
              style={{ marginLeft: `${String(12 + depth * 14)}px`, width: `${String(width)}%` }}
            />
          ))}
        </div>
      );
    }
    if (rows.length === 0) {
      if (filter.trim() === '') {
        return <p className="library__note">Die Bibliothek ist noch leer.</p>;
      }
      return (
        <p className="library__note" role="status">
          {search.isPending ? 'Sucht …' : `Keine Datei passt zu „${filter.trim()}“.`}
        </p>
      );
    }
    return (
      <LibraryTree
        rows={rows}
        openPath={openPath}
        onToggle={toggle}
        onOpenFile={openFile}
        onOpenSection={openSection}
        onNewFile={showNewFileDialog}
        onDeleteFile={deleteFile}
      />
    );
  }

  function renderDetail(loaded: VaultTree): ReactElement {
    if (openPath === null && candidatesOpen) {
      return (
        <div className="library__scroll">
          <CandidatesPane />
        </div>
      );
    }
    if (openPath === null) {
      return (
        <div className="library__scroll">
          <button
            type="button"
            className="library__button library__button--small library__back library__back--alone"
            onClick={showTree}
          >
            ← Bibliothek
          </button>
          <LibraryOverview
            tree={loaded}
            unsavedPaths={unsavedPaths}
            onOpenFile={(path: string): void => {
              openFile(path, null);
            }}
          />
        </div>
      );
    }
    const entry: LibraryEntry | null = findLibraryFile(loaded, openPath);
    if (entry === null) {
      return <LibraryMissingFile path={openPath} />;
    }
    // Ohne `key`: beim Wechsel der Datei tauscht der Editor nur seinen Inhalt.
    return (
      <LibraryFileView
        entry={entry}
        libraryDir={status?.dir ?? null}
        onBack={showTree}
        onDelete={(): void => {
          deleteLibraryFile(entry);
        }}
      />
    );
  }

  function renderContent(): ReactElement {
    if (status?.state === 'off') {
      return (
        <div className="library__empty">
          <b>Noch keine Bibliothek gewählt</b>
          <p>
            Wähle den Ordner mit Skills, Anweisungen und Wissen. Danach stehen hier alle Dateien zum
            Ansehen und Bearbeiten.
          </p>
          <button
            type="button"
            className="library__button library__button--primary"
            onClick={openSettings}
          >
            Ordner in den Einstellungen wählen
          </button>
        </div>
      );
    }
    const failure: string | null = tree === null ? (treeError ?? statusError) : null;
    if (failure !== null) {
      return (
        <div className="library__empty" role="alert">
          <b>Die Bibliothek ließ sich nicht laden</b>
          <p>{failure}</p>
          <button type="button" className="library__button" onClick={reload}>
            Erneut laden
          </button>
        </div>
      );
    }
    return (
      <>
        <LibraryToolbar
          status={status}
          isLoading={isTreeLoading}
          isScanning={isScanning}
          unsavedCount={unsavedPaths.length}
          searchError={search.error}
        />
        {treeError !== null && (
          <p className="library__stale" role="alert">
            Der Baum ist nicht aktuell: {treeError}{' '}
            <button
              type="button"
              className="library__button library__button--small"
              onClick={reload}
            >
              Erneut laden
            </button>
          </p>
        )}
        <div className="library__body" data-pane={pane}>
          <div className="library__left">
            <button
              type="button"
              className={`library__home${openPath === null && !candidatesOpen ? ' library__home--on' : ''}`}
              onClick={showOverview}
            >
              Übersicht
              {unsavedPaths.length > 0 && (
                <span className="library__unsaved library__unsaved--end">
                  {unsavedPaths.length} ungespeichert
                </span>
              )}
            </button>
            <button
              type="button"
              className={`library__home${openPath === null && candidatesOpen ? ' library__home--on' : ''}`}
              onClick={showCandidates}
            >
              {openCountText(openCandidateCount)}
            </button>
            <LibraryUndoBar placement="tree" />
            {renderTreeBody(tree)}
          </div>
          <div className="library__detail">
            <LibraryUndoBar placement="detail" />
            {/* Solange der Index lädt, wäre die Übersicht einer leeren Liste falsch. */}
            {tree !== null && !isTreeLoading && renderDetail(tree)}
          </div>
        </div>
        {tree !== null && renderNewFileDialog(tree)}
      </>
    );
  }

  return (
    <section className="library" aria-label="Bibliothek">
      {renderContent()}
    </section>
  );
}
