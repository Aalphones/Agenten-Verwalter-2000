import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { fileNameOf } from '@/features/vault/libraryPaths';
import type { PreviewMode } from '@/features/vault/libraryPaths';
import { designCandidatePreviewUrl } from '@/lib/designCandidates';
import { commandErrorText } from '@/lib/errors';
import { vaultPreviewUrl } from '@/lib/vault';
import './LibraryPreviewFrame.css';

const VIEWER_QUERY = '?view=1';

interface LibraryPreviewFrameProps {
  path: string;
  mode: Exclude<PreviewMode, null>;
  /** Letzte Änderung der Datei; ändert sie sich, lädt der Rahmen neu. */
  stamp: number;
  /** Nur für `page`: ein neuer Wert lädt die Seite neu, auch ohne neuen `stamp`. */
  revision?: string;
  /** Nur für Vorschläge: Kennung, deren Adresse der Rahmen statt der Adresse der Datei nimmt (der
   *  Vorschlag nennt die Vorschau-Datei selbst; `path` dient dann nur dem Titel). */
  candidate?: number;
}

interface Loaded {
  path: string;
  url: string | null;
  error: string | null;
}

/** Zeigt eine Datei der Bibliothek abgeschottet aus dem Artefakt-Server: HTML als Seite, alles
 *  andere in seiner Betrachter-Seite. */
export function LibraryPreviewFrame({
  path,
  mode,
  stamp,
  revision,
  candidate,
}: LibraryPreviewFrameProps): ReactElement {
  const [loaded, setLoaded] = useState<Loaded | null>(null);

  // Die Adresse gilt nur bis zum Ende der App, deshalb wird sie bei jedem Öffnen neu geholt.
  useEffect(() => {
    const controller = new AbortController();
    (candidate === undefined ? vaultPreviewUrl(path) : designCandidatePreviewUrl(candidate))
      .then((url: string) => {
        if (!controller.signal.aborted) {
          setLoaded({ path, url, error: null });
        }
      })
      .catch((reason: unknown) => {
        console.error('Vorschau-Adresse nicht geholt', reason);
        if (!controller.signal.aborted) {
          setLoaded({ path, url: null, error: commandErrorText(reason) });
        }
      });
    return (): void => {
      controller.abort();
    };
  }, [path, candidate]);

  if (loaded === null || loaded.path !== path) {
    return <p className="library__frame-note">Ansicht wird geladen …</p>;
  }
  if (loaded.url === null) {
    return (
      <p className="library__frame-note library__frame-note--error" role="alert">
        {loaded.error}
      </p>
    );
  }
  const pageQuery: string = revision === undefined ? '' : `?v=${revision}`;
  const source = `${loaded.url}${mode === 'viewer' ? VIEWER_QUERY : pageQuery}`;
  return (
    <iframe
      key={`${source}|${String(stamp)}`}
      className="library__frame"
      src={source}
      // Ohne `allow-same-origin`: die Seite erreicht den Verwalter nicht. Kein `srcdoc` — das erbte die App-CSP.
      sandbox="allow-scripts"
      title={`Ansicht ${fileNameOf(path)}`}
    />
  );
}
