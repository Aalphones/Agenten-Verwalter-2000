import type { ReactElement } from 'react';
import { formatClock } from '@/features/context/formatTokens';
import { isMirroredPath } from '@/features/vault/libraryPaths';
import { changedText, librarySizeText } from '@/features/vault/libraryTexts';
import type { VaultMirror } from '@/lib/bindings/VaultMirror';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import { useLibraryStore } from '@/stores/library';
import type { LibrarySaved } from '@/stores/library';
import './LibraryFileMeta.css';

interface LibraryFileMetaProps {
  file: VaultTreeFile;
  /** Voller Pfad auf der Platte. */
  fullPath: string;
}

/** Die Zeile unter dem Kopf: Ort, Größe, Stand und was mit `~\.claude` ist. */
export function LibraryFileMeta({ file, fullPath }: LibraryFileMetaProps): ReactElement {
  const saved: LibrarySaved | null = useLibraryStore((state) =>
    state.lastSaved?.path === file.path ? state.lastSaved : null,
  );
  const hasDiscarded: boolean = useLibraryStore((state) => state.lastDiscarded?.path === file.path);
  const restoreDiscarded = useLibraryStore((state) => state.restoreDiscarded);
  const isNew: boolean = useLibraryStore((state) => state.createdPaths.includes(file.path));

  function renderState(): ReactElement {
    if (saved?.origin === 'saved') {
      return (
        <span className="library__saved" role="status">
          ✓ gespeichert {formatClock(saved.savedAtMs)}
        </span>
      );
    }
    if (isNew) {
      return <span role="status">neu angelegt</span>;
    }
    return <span>geändert {changedText(file.modifiedMs, new Date())}</span>;
  }

  function renderLocalOnly(): ReactElement {
    return (
      <span
        className="library__local"
        title="Wissen und Gedächtnis lesen Agenten direkt aus der Bibliothek"
      >
        nur in der Bibliothek
      </span>
    );
  }

  function renderMirrored(): ReactElement {
    return (
      <span title="Nach dem Speichern kopiert der Abgleich die Datei nach ~\.claude">
        gespiegelt nach ~\.claude
      </span>
    );
  }

  function renderMirrorResult(mirror: VaultMirror, isRetried: boolean): ReactElement {
    switch (mirror.state) {
      case 'notMirrored':
        return renderLocalOnly();
      case 'mirrored':
        return renderMirrored();
      case 'pending':
        // Bei einem Skill kann der Satz eine andere Datei des Ordners meinen, nicht die gespeicherte.
        return (
          <span
            className="library__mirror--pending"
            title="Bei einem Skill kann das auch eine andere Datei des Ordners betreffen. Einzelheiten: Einstellungen › Umgebung."
          >
            Abgleich offen: {mirror.reason}
          </span>
        );
      case 'failed':
        return isRetried ? (
          <span>Spiegeln erneut angestoßen</span>
        ) : (
          <span className="library__mirror--failed">⚠ nicht nach ~\.claude gespiegelt</span>
        );
    }
  }

  function renderMirror(): ReactElement {
    if (saved !== null) {
      return renderMirrorResult(saved.mirror, saved.isMirrorRetried);
    }
    return isMirroredPath(file.path) ? renderMirrored() : renderLocalOnly();
  }

  return (
    <div className="library__meta">
      <span className="library__where" title={fullPath}>
        <bdi dir="ltr">{fullPath}</bdi>
      </span>
      <span>{librarySizeText(file.size)}</span>
      {hasDiscarded && (
        <span role="status">
          Verworfen ·{' '}
          <button
            type="button"
            className="library__button library__button--small library__button--quiet"
            onClick={restoreDiscarded}
          >
            Rückgängig
          </button>
        </span>
      )}
      {renderState()}
      {renderMirror()}
    </div>
  );
}
