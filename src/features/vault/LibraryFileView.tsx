import { lazy, Suspense, useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { LibraryConflictDialog } from '@/features/vault/LibraryConflictDialog';
import { LibraryFileBars } from '@/features/vault/LibraryFileBars';
import { LibraryFileMeta } from '@/features/vault/LibraryFileMeta';
import { LibraryHtmlPreview } from '@/features/vault/LibraryHtmlPreview';
import { LibraryMarkdownPreview } from '@/features/vault/LibraryMarkdownPreview';
import { LibraryPreviewFrame } from '@/features/vault/LibraryPreviewFrame';
import { extensionOf, fileNameOf, previewModeOf } from '@/features/vault/libraryPaths';
import type { PreviewMode } from '@/features/vault/libraryPaths';
import { pathInArtifact } from '@/features/vault/libraryRows';
import type { LibraryEntry } from '@/features/vault/libraryRows';
import { saveLibraryDraft } from '@/features/vault/librarySave';
import { useLibraryFile } from '@/features/vault/useLibraryFile';
import { groupLabel, subgroupLabel } from '@/features/vault/vaultGroups';
import { TrashIcon } from '@/features/vault/VaultIcons';
import { commandErrorText } from '@/lib/errors';
import { openVaultPath } from '@/lib/vault';
import { useLibraryStore } from '@/stores/library';
import type { LibraryFileMode } from '@/stores/library';
import './LibraryFileView.css';

// CodeMirror samt Sprachen lädt erst mit der ersten bearbeitbaren Datei, nicht beim Start der App.
const LibraryEditor = lazy(() => import('@/features/vault/LibraryEditor'));

const MARKDOWN_EXTENSION = 'md';

const FILE_MODES: readonly { mode: LibraryFileMode; label: string }[] = [
  { mode: 'edit', label: 'Bearbeiten' },
  { mode: 'preview', label: 'Vorschau' },
];

interface LibraryFileViewProps {
  entry: LibraryEntry;
  /** Ordner der Bibliothek auf der Platte; `null`, solange der Stand fehlt. */
  libraryDir: string | null;
  /** Zurück zum Baum (nur in schmaler Breite zu sehen). */
  onBack: () => void;
  /** Ohne Rückfrage in den Papierkorb. */
  onDelete: () => void;
}

function crumbsOf({ artifact, file }: LibraryEntry): string[] {
  const crumbs: string[] = [
    groupLabel(artifact.group),
    subgroupLabel(artifact.group, artifact.subgroup),
  ];
  if (artifact.isFolder) {
    crumbs.push(artifact.title, ...pathInArtifact(artifact, file.path).split('/').slice(0, -1));
  }
  return crumbs;
}

function fullPathOf(libraryDir: string | null, path: string): string {
  const relative: string = path.split('/').join('\\');
  return libraryDir === null ? relative : `${libraryDir.replace(/[\\/]+$/, '')}\\${relative}`;
}

/** Eine Datei der Bibliothek: Kopf mit Ort und Knöpfen, Meta-Zeile und Editor oder Ansicht. */
export function LibraryFileView({
  entry,
  libraryDir,
  onBack,
  onDelete,
}: LibraryFileViewProps): ReactElement {
  const [openFailure, setOpenFailure] = useState<{ path: string; message: string } | null>(null);
  const { file }: LibraryEntry = entry;
  const hasDraft: boolean = useLibraryStore((state) => state.drafts[file.path] !== undefined);
  const isLoaded: boolean = useLibraryStore((state) => state.loaded?.path === file.path);
  const loadError: string | null = useLibraryStore((state) =>
    state.loadError?.path === file.path ? state.loadError.message : null,
  );
  const isSaving: boolean = useLibraryStore((state) => state.savingPath === file.path);
  const conflictModifiedMs: number | null = useLibraryStore((state) =>
    state.conflict?.path === file.path ? state.conflict.modifiedMs : null,
  );
  const fileMode: LibraryFileMode = useLibraryStore((state) => state.fileMode);
  const setFileMode = useLibraryStore((state) => state.setFileMode);
  const discardDraft = useLibraryStore((state) => state.discardDraft);
  // Ein Entwurf bleibt bearbeitbar, auch wenn die Datei es auf der Platte nicht mehr ist.
  const isEditable: boolean = file.editable || hasDraft;
  const reload: () => void = useLibraryFile(file.path, file.modifiedMs, isEditable);
  const name: string = fileNameOf(file.path);
  const fullPath: string = fullPathOf(libraryDir, file.path);
  const previewMode: PreviewMode = previewModeOf(file.path);
  const extension: string = extensionOf(file.path);
  const isMarkdown: boolean = extension === MARKDOWN_EXTENSION;
  const hasPreview: boolean = isEditable && (isMarkdown || previewMode === 'page');
  const isPreview: boolean = hasPreview && fileMode === 'preview';
  const openError: string | null = openFailure?.path === file.path ? openFailure.message : null;

  // Strg S auch außerhalb des Editors, etwa in der Vorschau; im Editor hat dessen Tastenbelegung
  // das Ereignis schon verbraucht.
  useEffect(() => {
    if (!isEditable) {
      return undefined;
    }
    function handleKeyDown(event: KeyboardEvent): void {
      const isSaveKey: boolean =
        event.ctrlKey && !event.shiftKey && !event.altKey && event.key.toLowerCase() === 's';
      if (isSaveKey && !event.defaultPrevented) {
        event.preventDefault();
        saveLibraryDraft(file.path, false);
      }
    }
    window.addEventListener('keydown', handleKeyDown);
    return (): void => {
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [file.path, isEditable]);

  function open(reveal: boolean): void {
    setOpenFailure(null);
    openVaultPath(file.path, reveal).catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht geöffnet', reason);
      setOpenFailure({
        path: file.path,
        message: `„${name}“ ließ sich nicht öffnen: ${commandErrorText(reason)}`,
      });
    });
  }

  function renderOpenButton(reveal: boolean, long: string, short: string): ReactElement {
    return (
      <button
        type="button"
        className="library__button library__button--small"
        title={long}
        onClick={(): void => {
          open(reveal);
        }}
      >
        <span className="library__label-long">{long}</span>
        <span className="library__label-short">{short}</span>
      </button>
    );
  }

  function renderModeSwitch(): ReactElement {
    return (
      <span className="library__segment" role="group" aria-label="Ansicht der Datei">
        {FILE_MODES.map(({ mode, label }: { mode: LibraryFileMode; label: string }) => (
          <button
            key={mode}
            type="button"
            className="library__segment-button"
            aria-pressed={fileMode === mode}
            onClick={(): void => {
              setFileMode(mode);
            }}
          >
            {label}
          </button>
        ))}
      </span>
    );
  }

  function renderSaveButtons(): ReactElement {
    return (
      <>
        <button
          type="button"
          className="library__button library__button--small library__button--primary"
          title="Speichern (Strg S)"
          disabled={!hasDraft || isSaving}
          onClick={(): void => {
            saveLibraryDraft(file.path, false);
          }}
        >
          {saveLabel()}
        </button>
        {hasDraft && (
          <button
            type="button"
            className="library__button library__button--small library__button--quiet"
            disabled={isSaving}
            onClick={(): void => {
              discardDraft(file.path);
            }}
          >
            Verwerfen
          </button>
        )}
      </>
    );
  }

  function saveLabel(): ReactElement | string {
    if (isSaving) {
      return 'Speichert …';
    }
    if (!hasDraft) {
      return 'Gespeichert';
    }
    return (
      <>
        Speichern <kbd className="library__button-kbd">Strg S</kbd>
      </>
    );
  }

  function renderEditable(): ReactElement {
    if (!hasDraft && !isLoaded) {
      if (loadError === null) {
        return <p className="library__frame-note">Datei wird geladen …</p>;
      }
      return (
        <div className="library__empty" role="alert">
          <b>Die Datei ließ sich nicht lesen</b>
          <p>{loadError}</p>
          <button type="button" className="library__button" onClick={reload}>
            Erneut laden
          </button>
        </div>
      );
    }
    return (
      <>
        <Suspense fallback={<p className="library__frame-note">Editor wird geladen …</p>}>
          <LibraryEditor path={file.path} isHidden={isPreview} />
        </Suspense>
        {isPreview && renderPreview()}
      </>
    );
  }

  function renderPreview(): ReactElement {
    if (isMarkdown) {
      return <LibraryMarkdownPreview path={file.path} stamp={file.modifiedMs} />;
    }
    return (
      <LibraryHtmlPreview
        key={file.path}
        path={file.path}
        stamp={file.modifiedMs}
        hasDraft={hasDraft}
      />
    );
  }

  function renderBody(): ReactElement {
    if (isEditable) {
      return renderEditable();
    }
    if (previewMode !== null) {
      return <LibraryPreviewFrame path={file.path} mode={previewMode} stamp={file.modifiedMs} />;
    }
    return (
      <div className="library__empty">
        <b>Keine Ansicht für diesen Typ</b>
        <p>Mit „Extern öffnen“ geht die Datei im Standardprogramm auf.</p>
        <button
          type="button"
          className="library__button"
          onClick={(): void => {
            open(false);
          }}
        >
          Extern öffnen
        </button>
      </div>
    );
  }

  return (
    <>
      <div className="library__file-head">
        <button
          type="button"
          className="library__button library__button--small library__back"
          onClick={onBack}
        >
          ← Bibliothek
        </button>
        <span className="library__crumbs">
          {crumbsOf(entry).map((crumb: string, index: number) => (
            <span key={`${String(index)}:${crumb}`} className="library__crumb">
              {crumb}
              <span className="library__slash">/</span>
            </span>
          ))}
          <b className="library__file-name">{name}</b>
        </span>
        {hasPreview && renderModeSwitch()}
        <span className="library__actions">
          {isEditable && renderSaveButtons()}
          {renderOpenButton(true, 'Im Ordner zeigen', 'Ordner')}
          {renderOpenButton(false, 'Extern öffnen', 'Extern')}
          <button
            type="button"
            className="library__button library__button--small library__button--quiet library__button--danger"
            title="In den Papierkorb des Verwalters, Rückgängig möglich"
            aria-label="Löschen"
            disabled={isSaving}
            onClick={onDelete}
          >
            <TrashIcon size={12} />
            <span className="library__label-long">Löschen</span>
          </button>
        </span>
      </div>
      <LibraryFileMeta file={file} fullPath={fullPath} />
      <LibraryFileBars
        path={file.path}
        hasDraft={hasDraft}
        openError={openError}
        onReload={reload}
      />
      {!isEditable && previewMode !== null && (
        <p className="library__bar library__bar--plain">
          Nur Ansicht — {extension.toUpperCase()}-Dateien bearbeitet der Verwalter nicht.
        </p>
      )}
      {renderBody()}
      {conflictModifiedMs !== null && (
        <LibraryConflictDialog path={file.path} name={name} modifiedMs={conflictModifiedMs} />
      )}
    </>
  );
}
