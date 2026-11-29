import type { ReactElement } from 'react';
import { Markdown } from '@/components/Markdown';
import { useLibraryStore } from '@/stores/library';
import './LibraryMarkdownPreview.css';

/** Der YAML-Kopf ist Verwaltung, kein Text; als Markdown gelesen würde er zur Überschrift. */
const FRONTMATTER = /^---\n[\s\S]*?\n---(?:\n|$)/;

interface LibraryMarkdownPreviewProps {
  path: string;
}

/** Die Vorschau zeigt den aktuellen Text, also auch Ungespeichertes. */
export function LibraryMarkdownPreview({ path }: LibraryMarkdownPreviewProps): ReactElement {
  const text: string = useLibraryStore(
    (state) => state.drafts[path]?.text ?? (state.loaded?.path === path ? state.loaded.text : ''),
  );
  return (
    <div className="library__scroll">
      <div className="library__markdown">
        <Markdown text={text.replace(FRONTMATTER, '')} />
      </div>
    </div>
  );
}
