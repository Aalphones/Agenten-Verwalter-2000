import { useState } from 'react';
import type { ReactElement } from 'react';
import { LibraryPreviewFrame } from '@/features/vault/LibraryPreviewFrame';
import { useLibraryStore } from '@/stores/library';
import './LibraryHtmlPreview.css';

interface LibraryHtmlPreviewProps {
  path: string;
  /** Letzte Änderung der Datei auf der Platte. */
  stamp: number;
  hasDraft: boolean;
}

/** Eine HTML-Datei als Seite mit den Dateien ihres Ordners. Der Server liest von der Platte,
 *  deshalb zeigt sie den gespeicherten Stand und lädt nach jedem Speichern neu. */
export function LibraryHtmlPreview({
  path,
  stamp,
  hasDraft,
}: LibraryHtmlPreviewProps): ReactElement {
  const [reloadCount, setReloadCount] = useState<number>(0);
  const savedAtMs: number = useLibraryStore((state) =>
    state.lastSaved?.path === path ? state.lastSaved.savedAtMs : 0,
  );
  const folder: string = path.slice(0, path.lastIndexOf('/') + 1);

  return (
    <>
      <div className="library__preview-bar">
        <span className="library__bar-text">
          Vorschau mit den Dateien aus{' '}
          {folder === '' ? 'dem Ordner der Bibliothek' : <code>{folder}</code>}
        </span>
        {hasDraft && (
          <span className="library__mirror--pending">
            zeigt den gespeicherten Stand — erst speichern
          </span>
        )}
        <button
          type="button"
          className="library__button library__button--small library__button--quiet"
          onClick={(): void => {
            setReloadCount((previous: number) => previous + 1);
          }}
        >
          Neu laden
        </button>
      </div>
      <LibraryPreviewFrame
        path={path}
        mode="page"
        stamp={stamp}
        revision={`${String(reloadCount)}-${String(savedAtMs)}`}
      />
    </>
  );
}
