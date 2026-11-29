import type { ReactElement } from 'react';
import { useEnvironment } from '@/features/environment/useEnvironment';
import { useLibraryStore } from '@/stores/library';
import type { LibrarySaved, LibraryWriteOrigin } from '@/stores/library';
import './LibraryFileBars.css';

const UNMIRRORED_TITLES: Record<LibraryWriteOrigin, string> = {
  saved: 'Gespeichert, aber nicht gespiegelt:',
  created: 'Angelegt, aber nicht gespiegelt:',
  restored: 'Zurückgeholt, aber nicht gespiegelt:',
};

interface LibraryFileBarsProps {
  path: string;
  hasDraft: boolean;
  /** Fehler vom letzten „Im Ordner zeigen“ oder „Extern öffnen“. */
  openError: string | null;
  /** Erneut lesen, nachdem das Lesen gescheitert ist. */
  onReload: () => void;
}

/** Die Leisten zwischen Meta-Zeile und Ansicht: was gerade schiefgegangen ist. */
export function LibraryFileBars({
  path,
  hasDraft,
  openError,
  onReload,
}: LibraryFileBarsProps): ReactElement {
  const saveError: string | null = useLibraryStore((state) =>
    state.saveError?.path === path ? state.saveError.message : null,
  );
  const loadError: string | null = useLibraryStore((state) =>
    state.loadError?.path === path ? state.loadError.message : null,
  );
  const isDraftStoreFailing: boolean = useLibraryStore((state) => state.isDraftStoreFailing);
  const saved: LibrarySaved | null = useLibraryStore((state) =>
    state.lastSaved?.path === path ? state.lastSaved : null,
  );
  const retryMirror = useLibraryStore((state) => state.retryMirror);
  const { status, mirrorError, isMirroring, mirror } = useEnvironment();

  /** Warum nicht gespiegelt ist; `null`, wenn es nichts (mehr) zu melden gibt. */
  function mirrorProblem(): string | null {
    if (saved === null || saved.mirror.state !== 'failed') {
      return null;
    }
    if (!saved.isMirrorRetried || isMirroring) {
      return saved.mirror.message;
    }
    return mirrorError ?? status?.masterError ?? null;
  }

  const problem: string | null = mirrorProblem();

  return (
    <>
      {openError !== null && (
        <p className="library__bar library__bar--error" role="alert">
          {openError}
        </p>
      )}
      {saveError !== null && (
        <p className="library__bar library__bar--error" role="alert">
          {saveError}
        </p>
      )}
      {problem !== null && saved !== null && (
        <div className="library__bar library__bar--error" role="alert">
          <span className="library__bar-text">
            <b>{UNMIRRORED_TITLES[saved.origin]}</b> {problem}
          </span>
          <button
            type="button"
            className="library__button library__button--small"
            disabled={isMirroring}
            onClick={(): void => {
              retryMirror();
              mirror();
            }}
          >
            {isMirroring ? 'Spiegelt …' : 'Erneut spiegeln'}
          </button>
        </div>
      )}
      {loadError !== null && hasDraft && (
        <div className="library__bar library__bar--error" role="alert">
          <span className="library__bar-text">
            Datei nicht lesbar: {loadError} Dein Entwurf bleibt.
          </span>
          <button
            type="button"
            className="library__button library__button--small"
            onClick={onReload}
          >
            Erneut laden
          </button>
        </div>
      )}
      {hasDraft && isDraftStoreFailing && (
        <p className="library__bar" role="alert">
          Der Entwurf ließ sich nicht sichern und ginge beim Beenden verloren — bitte speichern.
        </p>
      )}
    </>
  );
}
