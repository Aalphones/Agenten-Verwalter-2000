import { useEffect, useRef, useState } from 'react';
import type { ReactElement } from 'react';
import { commandErrorText } from '@/lib/errors';
import { vaultExampleUrl } from '@/lib/vault';
import './LibraryExampleFrame.css';

type ExampleTheme = 'hell' | 'dunkel';

const START_HEIGHT = 120;
const MAX_HEIGHT = 1200;
const HEIGHT_MESSAGE = 'ui-beispiel-hoehe';

interface LibraryExampleFrameProps {
  path: string;
  /** Nummer unter den `html`-Blöcken der Datei, ab 0. */
  block: number;
  /** Nur für Vorschläge: Kennung, deren Stand statt der Datei gezeigt wird. */
  candidate?: number;
}

interface Loaded {
  key: string;
  url: string | null;
  error: string | null;
}

function appTheme(): ExampleTheme {
  const root: DOMTokenList = document.documentElement.classList;
  if (root.contains('dark')) {
    return 'dunkel';
  }
  if (root.contains('light')) {
    return 'hell';
  }
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dunkel' : 'hell';
}

function heightOf(data: unknown): number | null {
  if (typeof data !== 'object' || data === null) {
    return null;
  }
  const message = data as { type?: unknown; hoehe?: unknown };
  if (message.type !== HEIGHT_MESSAGE || typeof message.hoehe !== 'number') {
    return null;
  }
  return Number.isFinite(message.hoehe) && message.hoehe > 0 ? message.hoehe : null;
}

/** Ein `html`-Block eines Katalogs, gerendert im abgeschotteten Rahmen des Artefakt-Servers. */
export function LibraryExampleFrame({
  path,
  block,
  candidate,
}: LibraryExampleFrameProps): ReactElement {
  const [theme, setTheme] = useState<ExampleTheme>(appTheme);
  const [height, setHeight] = useState<number>(START_HEIGHT);
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const key = `${path}|${String(block)}|${theme}|${String(candidate ?? '')}`;

  // Die Adresse gilt nur bis zum Ende der App, deshalb wird sie bei jedem Öffnen neu geholt.
  useEffect(() => {
    const controller = new AbortController();
    vaultExampleUrl(path, block, theme, candidate)
      .then((url: string) => {
        if (!controller.signal.aborted) {
          setLoaded({ key, url, error: null });
        }
      })
      .catch((reason: unknown) => {
        console.error('Beispiel-Adresse nicht geholt', reason);
        if (!controller.signal.aborted) {
          setLoaded({ key, url: null, error: commandErrorText(reason) });
        }
      });
    return (): void => {
      controller.abort();
    };
  }, [key, path, block, theme, candidate]);

  // Die Seite der Sandbox hat die Herkunft „null“; der Absender wird über das Fenster erkannt.
  useEffect(() => {
    function onMessage(event: MessageEvent): void {
      if (frame.current === null || event.source !== frame.current.contentWindow) {
        return;
      }
      const next: number | null = heightOf(event.data);
      if (next !== null) {
        setHeight(Math.min(Math.ceil(next), MAX_HEIGHT));
      }
    }
    window.addEventListener('message', onMessage);
    return (): void => {
      window.removeEventListener('message', onMessage);
    };
  }, []);

  function renderFrame(): ReactElement {
    if (loaded === null || loaded.key !== key) {
      return <p className="library__example-note">Beispiel wird geladen …</p>;
    }
    if (loaded.url === null) {
      return (
        <p className="library__example-note library__example-note--error" role="alert">
          {loaded.error}
        </p>
      );
    }
    return (
      <iframe
        ref={frame}
        className="library__example-frame"
        src={loaded.url}
        style={{ height: `${String(height)}px` }}
        // Ohne `allow-same-origin`: das Beispiel erreicht den Verwalter nicht.
        sandbox="allow-scripts"
        title={`Beispiel ${String(block + 1)}`}
      />
    );
  }

  return (
    <figure className="library__example">
      <div className="library__example-bar" role="group" aria-label="Darstellung des Beispiels">
        {(['hell', 'dunkel'] as const).map((value: ExampleTheme) => (
          <button
            key={value}
            type="button"
            className={`library__example-theme${theme === value ? ' library__example-theme--on' : ''}`}
            aria-pressed={theme === value}
            onClick={(): void => {
              setTheme(value);
            }}
          >
            {value === 'hell' ? 'Hell' : 'Dunkel'}
          </button>
        ))}
      </div>
      {renderFrame()}
    </figure>
  );
}
