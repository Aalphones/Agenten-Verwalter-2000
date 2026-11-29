import type { ReactElement } from 'react';
import { useCopyFeedback, type CopyState } from '@/features/background/useCopyFeedback';
import { useLibraryStore } from '@/stores/library';

const COPY_LABELS: Record<CopyState, string> = {
  idle: 'Entwurf kopieren',
  copied: 'Kopiert',
  failed: 'Fehlgeschlagen',
};

/** Die offene Datei fehlt im Baum. Ein Entwurf dazu lässt sich noch retten oder verwerfen. */
export function LibraryMissingFile({ path }: { path: string }): ReactElement {
  const draftText: string | null = useLibraryStore((state) => state.drafts[path]?.text ?? null);
  const hasDiscarded: boolean = useLibraryStore((state) => state.lastDiscarded?.path === path);
  const discardDraft = useLibraryStore((state) => state.discardDraft);
  const restoreDiscarded = useLibraryStore((state) => state.restoreDiscarded);
  const showOverview = useLibraryStore((state) => state.showOverview);
  const { state: copyState, copy } = useCopyFeedback();

  return (
    <div className="library__empty">
      <b>Diese Datei steht nicht mehr in der Bibliothek</b>
      <p>{path}</p>
      {draftText !== null && (
        <>
          <p>
            Dazu gibt es ungespeicherte Änderungen. Kopiere sie, bevor du sie verwirfst, wenn du sie
            noch brauchst.
          </p>
          <button
            type="button"
            className="library__button library__button--primary"
            onClick={(): void => {
              copy(draftText);
            }}
          >
            {COPY_LABELS[copyState]}
          </button>
          <button
            type="button"
            className="library__button library__button--danger"
            onClick={(): void => {
              discardDraft(path);
            }}
          >
            Entwurf verwerfen
          </button>
        </>
      )}
      {hasDiscarded && (
        <p role="status">
          Verworfen ·{' '}
          <button
            type="button"
            className="library__button library__button--small library__button--quiet"
            onClick={restoreDiscarded}
          >
            Rückgängig
          </button>
        </p>
      )}
      <button type="button" className="library__button" onClick={showOverview}>
        Zur Übersicht
      </button>
    </div>
  );
}
