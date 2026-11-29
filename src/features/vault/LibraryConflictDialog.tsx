import type { ReactElement } from 'react';
import { Dialog } from '@/components/Dialog';
import { reloadDiscardingDraft, saveLibraryDraft } from '@/features/vault/librarySave';
import { changedText } from '@/features/vault/libraryTexts';
import { useLibraryStore } from '@/stores/library';
import './LibraryConflictDialog.css';

const TITLE_ID = 'library-conflict-title';

interface LibraryConflictDialogProps {
  path: string;
  name: string;
  /** Änderungszeit auf der Platte; `0`, wenn es die Datei nicht mehr gibt. */
  modifiedMs: number;
}

/** Speichern fand einen anderen Stand als beim Öffnen: nichts ist geschrieben. */
export function LibraryConflictDialog({
  path,
  name,
  modifiedMs,
}: LibraryConflictDialogProps): ReactElement {
  const closeConflict = useLibraryStore((state) => state.closeConflict);
  const isMissing: boolean = modifiedMs === 0;

  return (
    <Dialog labelledBy={TITLE_ID} className="library-conflict" onClose={closeConflict}>
      <h3 id={TITLE_ID} className="library-conflict__title">
        Datei wurde inzwischen geändert
      </h3>
      <p className="library-conflict__text">
        <b>{name}</b>{' '}
        {isMissing
          ? 'gibt es seit dem Öffnen nicht mehr — gelöscht oder umbenannt von einem Agenten, Google Drive oder einem anderen Programm.'
          : `ist seit dem Öffnen woanders gespeichert worden (${changedText(modifiedMs, new Date())}) — von einem Agenten, Google Drive oder einem anderen Programm.`}
      </p>
      <p className="library-conflict__text">Deine Änderungen sind noch nicht gespeichert.</p>
      <div className="library-conflict__actions">
        <button
          type="button"
          className="library__button library__button--quiet"
          onClick={closeConflict}
        >
          Abbrechen
        </button>
        {!isMissing && (
          <button
            type="button"
            className="library__button library__button--danger"
            onClick={(): void => {
              reloadDiscardingDraft(path);
            }}
          >
            Neu laden, meine verwerfen
          </button>
        )}
        <button
          type="button"
          className="library__button library__button--primary"
          onClick={(): void => {
            saveLibraryDraft(path, true);
          }}
        >
          Meine Fassung speichern
        </button>
      </div>
    </Dialog>
  );
}
