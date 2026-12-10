import { useCallback, useEffect, useMemo, useRef } from 'react';
import type { ReactElement } from 'react';
import { Markdown } from '@/components/Markdown';
import type { RenderBlock } from '@/components/Markdown';
import { LibraryExampleFrame } from '@/features/vault/LibraryExampleFrame';
import { useLibraryStore } from '@/stores/library';
import './LibraryMarkdownPreview.css';

/** Der YAML-Kopf ist Verwaltung, kein Text; als Markdown gelesen würde er zur Überschrift. */
const FRONTMATTER = /^---\r?\n[\s\S]*?\r?\n---(?:\r?\n|$)/;
const EXAMPLE_KEY = /^beispiel[ \t]*:/m;

interface LibraryMarkdownPreviewProps {
  path: string;
  stamp: number;
}

/** Den Kopf durch gleich viele Leerzeilen ersetzen: so entspricht die Zeile einer Überschrift im
 *  Text der Zeile in der Datei, auf die der Baum zeigt. */
function withoutHead(text: string): { body: string; hasExample: boolean } {
  const head: string | undefined = FRONTMATTER.exec(text)?.[0];
  if (head === undefined) {
    return { body: text, hasExample: false };
  }
  const lines: number = head.split('\n').length - 1;
  return { body: '\n'.repeat(lines) + text.slice(head.length), hasExample: EXAMPLE_KEY.test(head) };
}

/** Die Vorschau zeigt den aktuellen Text, also auch Ungespeichertes; Beispiele zeigen den
 *  gespeicherten Stand, weil der Artefakt-Server die Datei liest. */
export function LibraryMarkdownPreview({ path, stamp }: LibraryMarkdownPreviewProps): ReactElement {
  const text: string = useLibraryStore(
    (state) => state.drafts[path]?.text ?? (state.loaded?.path === path ? state.loaded.text : ''),
  );
  const savedText: string | null = useLibraryStore((state) =>
    state.loaded?.path === path ? state.loaded.text : null,
  );
  const savedAtMs: number = useLibraryStore((state) =>
    state.lastSaved?.path === path ? state.lastSaved.savedAtMs : 0,
  );
  const previewLine: number | null = useLibraryStore((state) => state.previewLine);
  const clearPreviewLine = useLibraryStore((state) => state.clearPreviewLine);
  const root = useRef<HTMLDivElement>(null);
  const { body, hasExample } = useMemo(() => withoutHead(text), [text]);

  const renderBlock: RenderBlock = useCallback(
    (language: string, _code: string, index: number): ReactElement | null =>
      language === 'html' ? (
        <LibraryExampleFrame
          key={`${path}|${String(index)}|${String(stamp)}|${String(savedAtMs)}`}
          path={path}
          block={index}
        />
      ) : null,
    [path, stamp, savedAtMs],
  );

  // Rollt zur Überschrift, die der Baum angeklickt hat; fehlt sie noch, versucht es der nächste Text.
  useEffect(() => {
    if (previewLine === null || root.current === null) {
      return;
    }
    const heading: Element | null = root.current.querySelector(
      `[data-line="${String(previewLine)}"]`,
    );
    if (heading !== null) {
      heading.scrollIntoView({ block: 'start' });
      clearPreviewLine();
    }
  }, [previewLine, body, clearPreviewLine]);

  const isStale: boolean = hasExample && savedText !== null && savedText !== text;
  return (
    <div className="library__scroll">
      <div className="library__markdown" ref={root}>
        {isStale && (
          <p className="library__markdown-note" role="status">
            Die Beispiele zeigen den gespeicherten Stand, nicht den ungespeicherten Text.
          </p>
        )}
        <Markdown text={body} {...(hasExample ? { renderBlock } : {})} />
      </div>
    </div>
  );
}
