import { closeBrackets, closeBracketsKeymap } from '@codemirror/autocomplete';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { css } from '@codemirror/lang-css';
import { html } from '@codemirror/lang-html';
import { javascript } from '@codemirror/lang-javascript';
import { json } from '@codemirror/lang-json';
import { markdown } from '@codemirror/lang-markdown';
import { python } from '@codemirror/lang-python';
import { xml } from '@codemirror/lang-xml';
import { yaml, yamlFrontmatter } from '@codemirror/lang-yaml';
import {
  bracketMatching,
  foldGutter,
  foldKeymap,
  HighlightStyle,
  indentOnInput,
  syntaxHighlighting,
} from '@codemirror/language';
import {
  highlightSelectionMatches,
  openSearchPanel,
  search,
  searchKeymap,
} from '@codemirror/search';
import { EditorState } from '@codemirror/state';
import type { Extension } from '@codemirror/state';
import {
  crosshairCursor,
  drawSelection,
  dropCursor,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
  rectangularSelection,
} from '@codemirror/view';
import { tags } from '@lezer/highlight';
import { extensionOf } from '@/features/vault/libraryPaths';

/** Die Sprache nach der Endung; ohne passende bleibt der Text ungefärbt. */
export function languageFor(path: string): Extension {
  switch (extensionOf(path)) {
    case 'md':
      return yamlFrontmatter({ content: markdown() });
    case 'html':
    case 'htm':
      return html();
    case 'svg':
    case 'xml':
      return xml();
    case 'css':
      return css();
    case 'js':
    case 'mjs':
    case 'cjs':
    case 'jsx':
      return javascript({ jsx: true });
    case 'ts':
      return javascript({ typescript: true });
    case 'tsx':
      return javascript({ typescript: true, jsx: true });
    case 'json':
      return json();
    case 'yaml':
    case 'yml':
      return yaml();
    case 'py':
      return python();
    default:
      return [];
  }
}

// Jedes Tag darf nur in einer Zeile stehen: eine spätere ersetzt die frühere, statt sie zu ergänzen.
export const highlightStyle: HighlightStyle = HighlightStyle.define([
  { tag: [tags.keyword, tags.tagName], color: 'var(--color-code-keyword)' },
  { tag: tags.heading, color: 'var(--color-code-keyword)', fontWeight: '700' },
  { tag: [tags.string, tags.attributeValue], color: 'var(--color-code-string)' },
  { tag: [tags.comment, tags.quote], color: 'var(--color-code-comment)' },
  { tag: [tags.number, tags.bool, tags.atom], color: 'var(--color-code-number)' },
  {
    tag: [tags.function(tags.variableName), tags.link, tags.url],
    color: 'var(--color-code-function)',
  },
  {
    tag: [tags.typeName, tags.className, tags.propertyName, tags.attributeName],
    color: 'var(--color-code-type)',
  },
  { tag: [tags.variableName, tags.monospace], color: 'var(--color-code-variable)' },
  { tag: tags.strong, fontWeight: '700' },
  { tag: tags.emphasis, fontStyle: 'italic' },
]);

const SEARCH_MATCH = 'color-mix(in srgb, var(--color-status-waiting) 24%, transparent)';
const ACTIVE_LINE = 'color-mix(in srgb, var(--color-bg-hover) 60%, transparent)';

/** Nur Tokens der App: Hell und Dunkel wechseln damit ohne zweites Theme. */
export const editorTheme: Extension = EditorView.theme({
  '&': {
    backgroundColor: 'var(--color-bg-base)',
    color: 'var(--color-fg-primary)',
    fontSize: '12.5px',
  },
  '&.cm-focused': { outline: 'none' },
  '.cm-scroller': {
    fontFamily: 'var(--font-mono)',
    lineHeight: '1.55',
    fontVariantLigatures: 'none',
  },
  '.cm-gutters': {
    backgroundColor: 'var(--color-bg-base)',
    color: 'var(--color-fg-muted)',
    border: 'none',
    borderRight: '1px solid var(--color-border-subtle)',
  },
  '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: ACTIVE_LINE },
  '.cm-cursor, .cm-dropCursor': { borderLeftColor: 'var(--color-fg-primary)' },
  // Derselbe Selektor wie im Grundstil des Pakets, sonst gewinnt dessen Auswahlfarbe.
  '.cm-selectionBackground, &.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground':
    { backgroundColor: 'var(--color-bg-selected)' },
  '.cm-selectionMatch': { backgroundColor: 'var(--color-accent-subtle)' },
  '.cm-searchMatch': { backgroundColor: SEARCH_MATCH },
  '.cm-searchMatch-selected': {
    backgroundColor: SEARCH_MATCH,
    outline: '1px solid var(--color-status-waiting)',
  },
  '&.cm-focused .cm-matchingBracket': {
    backgroundColor: 'var(--color-accent-subtle)',
    outline: '1px solid var(--color-border)',
  },
  '.cm-foldPlaceholder': {
    backgroundColor: 'var(--color-bg-hover)',
    border: '1px solid var(--color-border)',
    color: 'var(--color-fg-muted)',
  },
  '.cm-panels': {
    backgroundColor: 'var(--color-bg-sidebar)',
    color: 'var(--color-fg-primary)',
  },
  '.cm-panels.cm-panels-top': { borderBottom: '1px solid var(--color-border)' },
  '.cm-panels.cm-panels-bottom': { borderTop: '1px solid var(--color-border)' },
  '.cm-panel.cm-search': { fontFamily: 'var(--font-sans)' },
  '.cm-textfield': {
    backgroundColor: 'var(--color-bg-surface)',
    border: '1px solid var(--color-border)',
    borderRadius: 'var(--radius-sm)',
    color: 'var(--color-fg-primary)',
  },
  '.cm-button': {
    backgroundColor: 'var(--color-bg-surface)',
    backgroundImage: 'none',
    border: '1px solid var(--color-border)',
    borderRadius: 'var(--radius-sm)',
    color: 'var(--color-fg-primary)',
  },
  '.cm-button:active': { backgroundColor: 'var(--color-bg-hover)', backgroundImage: 'none' },
  '.cm-panel.cm-search [name="close"]': { color: 'var(--color-fg-secondary)' },
});

/** Die Beschriftungen, die die Pakete selbst anzeigen oder vorlesen. */
const GERMAN_PHRASES: Record<string, string> = {
  Find: 'Suchen',
  Replace: 'Ersetzen',
  next: 'weiter',
  previous: 'zurück',
  all: 'alle',
  'match case': 'Groß/klein beachten',
  regexp: 'Regex',
  'by word': 'ganzes Wort',
  replace: 'ersetzen',
  'replace all': 'alle ersetzen',
  close: 'schließen',
  'current match': 'aktueller Treffer',
  'replaced $ matches': '$ Treffer ersetzt',
  'replaced match on line $': 'Treffer in Zeile $ ersetzt',
  'on line': 'in Zeile',
  'Go to line': 'Gehe zu Zeile',
  go: 'los',
  'Fold line': 'Zeile einklappen',
  'Unfold line': 'Zeile ausklappen',
  'folded code': 'eingeklappter Text',
  unfold: 'ausklappen',
};

/** Alles außer Sprache und Änderungs-Meldung; `onSave` hängt an Strg S. */
export function baseExtensions(onSave: () => void): Extension[] {
  return [
    lineNumbers(),
    foldGutter(),
    highlightSpecialChars(),
    history(),
    drawSelection(),
    dropCursor(),
    EditorState.allowMultipleSelections.of(true),
    EditorState.phrases.of(GERMAN_PHRASES),
    indentOnInput(),
    syntaxHighlighting(highlightStyle),
    bracketMatching(),
    closeBrackets(),
    rectangularSelection(),
    crosshairCursor(),
    highlightActiveLine(),
    highlightActiveLineGutter(),
    highlightSelectionMatches(),
    search({ top: true }),
    EditorView.lineWrapping,
    keymap.of([
      {
        key: 'Mod-s',
        run: (): boolean => {
          onSave();
          return true;
        },
      },
      // Ersetzen steckt in derselben Leiste wie Suchen; das Paket belegt nur Strg F.
      { key: 'Mod-h', run: openSearchPanel, scope: 'editor search-panel' },
      ...closeBracketsKeymap,
      ...defaultKeymap,
      ...searchKeymap,
      ...historyKeymap,
      ...foldKeymap,
      indentWithTab,
    ]),
    editorTheme,
  ];
}
