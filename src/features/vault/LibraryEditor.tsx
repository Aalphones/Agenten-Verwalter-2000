import { Compartment, EditorState } from '@codemirror/state';
import type { Line } from '@codemirror/state';
import { EditorView } from '@codemirror/view';
import type { ViewUpdate } from '@codemirror/view';
import { useEffect, useRef } from 'react';
import type { ReactElement } from 'react';
import { baseExtensions, languageFor } from '@/features/vault/editor/setup';
import { fileNameOf } from '@/features/vault/libraryPaths';
import { saveLibraryDraft } from '@/features/vault/librarySave';
import { useLibraryStore } from '@/stores/library';
import './LibraryEditor.css';

interface LibraryEditorProps {
  path: string;
  /** In der Vorschau bleibt der Editor eingehängt, damit Verlauf und Cursor erhalten bleiben. */
  isHidden: boolean;
}

const language = new Compartment();

/** Der Text, den der Editor zeigt: der Entwurf, sonst der Stand auf der Platte. */
function bufferTextOf(path: string): string {
  const { drafts, loaded } = useLibraryStore.getState();
  return drafts[path]?.text ?? (loaded?.path === path ? loaded.text : '');
}

function createEditorState(path: string): EditorState {
  return EditorState.create({
    doc: bufferTextOf(path),
    extensions: [
      baseExtensions((): void => {
        saveLibraryDraft(path, false);
      }),
      language.of(languageFor(path)),
      EditorView.contentAttributes.of({ 'aria-label': `Inhalt von ${fileNameOf(path)}` }),
      EditorView.updateListener.of((update: ViewUpdate): void => {
        if (update.docChanged) {
          useLibraryStore.getState().editText(path, update.state.doc.toString());
        }
      }),
    ],
  });
}

/** CodeMirror für die offene Datei. Liest den Text selbst aus dem Store und abonniert ihn nicht:
 *  Tippen zeichnet nichts neu. Erst wenn eingehängt werden darf, wenn der Text da ist. */
export default function LibraryEditor({ path, isHidden }: LibraryEditorProps): ReactElement {
  const hostRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<EditorView | null>(null);
  const contentVersion: number = useLibraryStore((state) => state.contentVersion);
  const openLine: number | null = useLibraryStore((state) => state.openLine);
  const clearOpenLine = useLibraryStore((state) => state.clearOpenLine);

  useEffect(() => {
    const host: HTMLDivElement | null = hostRef.current;
    if (host === null) {
      return undefined;
    }
    const view = new EditorView({ parent: host });
    viewRef.current = view;
    return (): void => {
      viewRef.current = null;
      view.destroy();
    };
  }, []);

  // Andere Datei oder Austausch von außen (neu geladen, verworfen): neuer Zustand samt Verlauf.
  useEffect(() => {
    viewRef.current?.setState(createEditorState(path));
  }, [path, contentVersion]);

  // Nach dem Effekt darüber, damit der Sprung den neuen Text trifft.
  useEffect(() => {
    const view: EditorView | null = viewRef.current;
    if (view === null || openLine === null) {
      return;
    }
    const line: Line = view.state.doc.line(Math.min(Math.max(openLine, 1), view.state.doc.lines));
    view.dispatch({
      selection: { anchor: line.from },
      effects: EditorView.scrollIntoView(line.from, { y: 'center' }),
    });
    view.focus();
    clearOpenLine();
  }, [openLine, path, contentVersion, clearOpenLine]);

  return (
    <div ref={hostRef} className={`library__editor${isHidden ? ' library__editor--hidden' : ''}`} />
  );
}
