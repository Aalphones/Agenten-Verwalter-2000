import { isValidElement, useContext, useMemo } from 'react';
import type { ComponentProps, ReactElement, ReactNode } from 'react';
import ReactMarkdown, { defaultUrlTransform } from 'react-markdown';
import type { Components, ExtraProps, Options } from 'react-markdown';
import rehypeHighlight from 'rehype-highlight';
import remarkGfm from 'remark-gfm';
import { common } from 'lowlight';
import powershell from 'highlight.js/lib/languages/powershell';
import { CodeBlock } from '@/components/CodeBlock';
import { ExternalLink } from '@/components/ExternalLink';
import { FileLink } from '@/components/FileLink';
import { FileLinkSessionContext } from '@/components/FileLinkSessionContext';
import { rehypeSourcePosition } from '@/components/rehypeSourcePosition';
import { remarkBreakTags } from '@/components/remarkBreakTags';
import type { LinkSession } from '@/features/files/openFromLink';
import { rehypeUnsourced } from '@/features/sourcing/rehypeUnsourced';
import { filePathOf } from '@/lib/fileLinks';
import '@/features/sourcing/Unsourced.css';
import './Markdown.css';

/** Was vor einen Code-Block gesetzt wird: Sprache, Inhalt und Nummer unter den Blöcken derselben
 *  Sprache (ab 0). `null`: nichts. Die Funktion sollte stabil sein (`useCallback`), sonst rendert
 *  der ganze Text bei jedem Zeichnen neu. */
export type RenderBlock = (language: string, code: string, index: number) => ReactElement | null;

interface MarkdownProps {
  text: string;
  /** Angaben, die als „ohne Fundstelle“ markiert werden; leer = keine Markierung. */
  unsourced?: readonly string[];
  renderBlock?: RenderBlock;
}

interface ScrollableTableProps {
  children?: ReactNode;
}

interface InlineCodeProps {
  className?: string | undefined;
  children?: ReactNode;
}

interface MarkdownLinkProps {
  href?: string | undefined;
  children?: ReactNode;
}

// Absoluter Windows-Pfad; der Backslash kommt aus mdast-util-to-hast als `%5C` an.
const WINDOWS_PATH_URL = /^[a-z]:(?:[\\/]|%5c)/i;
const FILE_URL = /^file:\/\/\//i;

const REMARK_PLUGINS: NonNullable<Options['remarkPlugins']> = [remarkGfm, remarkBreakTags];

// `common` kennt kein PowerShell; `detect: false`, damit nur Blöcke mit Sprachangabe gefärbt werden.
const REHYPE_PLUGINS: NonNullable<Options['rehypePlugins']> = [
  rehypeSourcePosition,
  [rehypeHighlight, { detect: false, languages: { ...common, powershell } }],
];

const NO_NEEDLES: readonly string[] = [];

// Breite Tabellen scrollen in einer eigenen Hülle, statt den Chat aufzuweiten.
function ScrollableTable({ children }: ScrollableTableProps): ReactElement {
  return (
    <div className="markdown__table-scroll">
      <table>{children}</table>
    </div>
  );
}

// Der Text eines Inline-Codes; eine Marke teilt ihn in Strings und `span`-Elemente. `null`, sobald
// etwas anderes darin steckt.
function plainTextOf(node: ReactNode): string | null {
  if (typeof node === 'string') {
    return node;
  }
  if (Array.isArray(node)) {
    const parts: (string | null)[] = node.map((part: ReactNode) => plainTextOf(part));
    return parts.includes(null) ? null : parts.join('');
  }
  if (isValidElement<{ children?: ReactNode }>(node) && node.type === 'span') {
    return plainTextOf(node.props.children);
  }
  return null;
}

// Läuft auch für das `code` in Codeblöcken: deren Text endet immer auf `\n` (oder ist nach der
// Färbung kein einzelner String mehr) und wird so nie zum Dateiverweis.
function InlineCode({ className, children }: InlineCodeProps): ReactElement {
  const session: LinkSession | null = useContext(FileLinkSessionContext);
  const code: ReactElement = <code className={className}>{children}</code>;
  const text: string | null = plainTextOf(children);
  if (session === null || text === null || text.endsWith('\n')) {
    return code;
  }
  const path: string | null = filePathOf(text);
  if (path === null) {
    return code;
  }
  return (
    <FileLink session={session} path={path}>
      {code}
    </FileLink>
  );
}

function MarkdownLink({ href, children }: MarkdownLinkProps): ReactElement {
  const session: LinkSession | null = useContext(FileLinkSessionContext);
  const path: string | null =
    session === null || href === undefined ? null : filePathOf(decodeHref(href));
  if (session === null || path === null) {
    return <ExternalLink href={href}>{children}</ExternalLink>;
  }
  return (
    <FileLink session={session} path={path}>
      {children}
    </FileLink>
  );
}

function decodeHref(href: string): string {
  try {
    return decodeURI(href);
  } catch {
    return href;
  }
}

// Ohne Ausnahme verwirft react-markdown `C:\…` (gilt ihm als unbekanntes Protokoll) und `file:///…`.
// Geöffnet wird beides nur über `FileLink`, also nach der Prüfung im Core.
function transformUrl(url: string): string {
  if (WINDOWS_PATH_URL.test(url) || FILE_URL.test(url)) {
    return url;
  }
  return defaultUrlTransform(url);
}

const COMPONENTS: Components = {
  pre: CodeBlock,
  code: InlineCode,
  a: MarkdownLink,
  table: ScrollableTable,
};

type HastChild = NonNullable<ExtraProps['node']>['children'][number];

// Der Text eines Code-Blocks aus dem Baum: vor der Färbung ein Text, danach viele `span`.
function textOfNode(node: HastChild): string {
  if (node.type === 'text') {
    return node.value;
  }
  return node.type === 'element' ? node.children.map(textOfNode).join('') : '';
}

/** Ein Code-Block mit dem, was `renderBlock` davor setzt; ohne Antwort nur der Block. */
function codeBlockWith(renderBlock: RenderBlock): NonNullable<Components['pre']> {
  return function CodeBlockWithBefore({
    node,
    children,
  }: ComponentProps<'pre'> & ExtraProps): ReactElement {
    const language: unknown = node?.properties['dataLanguage'];
    const index: unknown = node?.properties['dataBlockIndex'];
    const before: ReactElement | null =
      node !== undefined && typeof language === 'string' && typeof index === 'number'
        ? renderBlock(language, node.children.map(textOfNode).join(''), index)
        : null;
    return (
      <>
        {before}
        <CodeBlock>{children}</CodeBlock>
      </>
    );
  };
}

export function Markdown({
  text,
  unsourced = NO_NEEDLES,
  renderBlock,
}: MarkdownProps): ReactElement {
  const rehypePlugins: NonNullable<Options['rehypePlugins']> = useMemo(
    () =>
      unsourced.length === 0
        ? REHYPE_PLUGINS
        : [[rehypeUnsourced, { needles: unsourced }], ...REHYPE_PLUGINS],
    [unsourced],
  );
  const components: Components = useMemo(
    () =>
      renderBlock === undefined ? COMPONENTS : { ...COMPONENTS, pre: codeBlockWith(renderBlock) },
    [renderBlock],
  );
  return (
    <div className="markdown">
      <ReactMarkdown
        remarkPlugins={REMARK_PLUGINS}
        rehypePlugins={rehypePlugins}
        components={components}
        urlTransform={transformUrl}
      >
        {text}
      </ReactMarkdown>
    </div>
  );
}
