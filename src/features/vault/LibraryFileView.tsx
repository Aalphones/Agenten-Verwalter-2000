import { useState } from 'react';
import type { ReactElement } from 'react';
import { LibraryPreviewFrame } from '@/features/vault/LibraryPreviewFrame';
import {
  extensionOf,
  fileNameOf,
  isMirroredPath,
  previewModeOf,
} from '@/features/vault/libraryPaths';
import type { PreviewMode } from '@/features/vault/libraryPaths';
import { pathInArtifact } from '@/features/vault/libraryRows';
import type { LibraryEntry } from '@/features/vault/libraryRows';
import { changedText, librarySizeText } from '@/features/vault/libraryTexts';
import { groupLabel, subgroupLabel } from '@/features/vault/vaultGroups';
import { commandErrorText } from '@/lib/errors';
import { openVaultPath } from '@/lib/vault';
import './LibraryFileView.css';

interface LibraryFileViewProps {
  entry: LibraryEntry;
  /** Ordner der Bibliothek auf der Platte; `null`, solange der Stand fehlt. */
  libraryDir: string | null;
  /** Zurück zum Baum (nur in schmaler Breite zu sehen). */
  onBack: () => void;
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

/** Eine Datei der Bibliothek: Kopf mit Ort und Knöpfen, Meta-Zeile und Ansicht. */
export function LibraryFileView({ entry, libraryDir, onBack }: LibraryFileViewProps): ReactElement {
  const [openError, setOpenError] = useState<string | null>(null);
  const { file }: LibraryEntry = entry;
  const name: string = fileNameOf(file.path);
  const fullPath: string = fullPathOf(libraryDir, file.path);
  const previewMode: PreviewMode = previewModeOf(file.path);
  const extension: string = extensionOf(file.path).toUpperCase();

  function open(reveal: boolean): void {
    setOpenError(null);
    openVaultPath(file.path, reveal).catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht geöffnet', reason);
      setOpenError(`„${name}“ ließ sich nicht öffnen: ${commandErrorText(reason)}`);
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

  function renderBody(): ReactElement {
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
        <span className="library__actions">
          {renderOpenButton(true, 'Im Ordner zeigen', 'Ordner')}
          {renderOpenButton(false, 'Extern öffnen', 'Extern')}
        </span>
      </div>
      <div className="library__meta">
        <span className="library__where" title={fullPath}>
          <bdi dir="ltr">{fullPath}</bdi>
        </span>
        <span>{librarySizeText(file.size)}</span>
        <span>geändert {changedText(file.modifiedMs, new Date())}</span>
        {isMirroredPath(file.path) ? (
          <span title="Nach dem Speichern kopiert der Abgleich die Datei nach ~\.claude">
            gespiegelt nach ~\.claude
          </span>
        ) : (
          <span
            className="library__local"
            title="Wissen und Gedächtnis lesen Agenten direkt aus der Bibliothek"
          >
            nur in der Bibliothek
          </span>
        )}
      </div>
      {openError !== null && (
        <p className="library__open-error" role="alert">
          {openError}
        </p>
      )}
      {!file.editable && previewMode !== null && (
        <p className="library__read-only">
          Nur Ansicht — {extension}-Dateien bearbeitet der Verwalter nicht.
        </p>
      )}
      {renderBody()}
    </>
  );
}
