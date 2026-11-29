import type { ReactElement } from 'react';
import { undoLibraryDelete } from '@/features/vault/libraryRemove';
import type { MirrorCopy } from '@/lib/bindings/MirrorCopy';
import { useLibraryStore } from '@/stores/library';
import type { LibraryRemoval } from '@/stores/library';
import './LibraryFileBars.css';

const RESTORE_BLOCKED_TEXT = 'Am alten Ort liegt wieder eine Datei — nichts überschrieben.';

function mirrorCopyText(copy: MirrorCopy): string {
  switch (copy.state) {
    case 'notMirrored':
      return '';
    case 'removed':
      return ' · auch aus ~\\.claude entfernt';
    case 'kept':
      return ' · Kopie in ~\\.claude weicht ab und bleibt';
  }
}

/** Die Leiste nach dem Löschen. `placement` unterscheidet die beiden Orte: über der rechten Seite
 *  und, nur schmal sichtbar, über dem Baum. */
export function LibraryUndoBar({
  placement,
}: {
  placement: 'detail' | 'tree';
}): ReactElement | null {
  const removal: LibraryRemoval | null = useLibraryStore((state) => state.removal);
  if (removal === null) {
    return null;
  }
  const className = `library__bar library__undo--${placement}`;

  if (removal.kind === 'restoreBlocked') {
    return (
      <p className={className} role="status">
        {RESTORE_BLOCKED_TEXT}
      </p>
    );
  }
  if (removal.kind === 'deleteFailed') {
    return (
      <p className={`${className} library__bar--error`} role="alert">
        {removal.message}
      </p>
    );
  }
  const { deleted, draft, isRestoring, error } = removal;
  return (
    <div className={className} role="status">
      <span
        className="library__bar-text"
        title={deleted.mirrorCopy.state === 'kept' ? deleted.mirrorCopy.reason : undefined}
      >
        <b>Gelöscht:</b> {deleted.path}
        {mirrorCopyText(deleted.mirrorCopy)}
        {draft !== null && ' · samt ungespeicherten Änderungen'}
        {error !== null && <span className="library__undo-error"> · {error}</span>}
      </span>
      <button
        type="button"
        className="library__button library__button--small"
        disabled={isRestoring}
        onClick={undoLibraryDelete}
      >
        {isRestoring ? 'Holt zurück …' : 'Rückgängig'}
      </button>
    </div>
  );
}
