// Bewusst schmale eigene Form statt der Typen aus `hast`: das Paket ist keine direkte Abhängigkeit
// und unter pnpm von hier aus nicht auflösbar. Jeder hast-Knoten ist dazu zuweisbar.
interface HastNode {
  type: string;
  tagName?: string;
  properties?: Record<string, unknown>;
  children?: HastNode[];
  position?: { start?: { line?: number } };
}

const HEADING_TAGS: ReadonlySet<string> = new Set(['h1', 'h2', 'h3', 'h4', 'h5', 'h6']);
const LANGUAGE_CLASS = /(?:^|\s)language-(\S+)/;

function languageOf(pre: HastNode): string | null {
  const code: HastNode | undefined = pre.children?.[0];
  const classes: unknown = code?.properties?.['className'];
  if (code?.tagName !== 'code' || !Array.isArray(classes)) {
    return null;
  }
  for (const entry of classes as unknown[]) {
    const match: RegExpMatchArray | null =
      typeof entry === 'string' ? entry.match(LANGUAGE_CLASS) : null;
    if (match !== null) {
      return match[1] ?? null;
    }
  }
  return null;
}

/** Hängt an jede Überschrift ihre Zeile im Text (`data-line`) und an jeden Code-Block seine Sprache
 *  und seine Nummer unter den Blöcken derselben Sprache, ab 0 (`data-language`, `data-block-index`).
 *  Die Zeile ist die im übergebenen Text; wer sie mit einer Datei abgleicht, lässt den Kopf als
 *  Leerzeilen darin stehen. */
export function rehypeSourcePosition(): (tree: HastNode) => void {
  return (tree: HastNode): void => {
    const seen = new Map<string, number>();
    const visit = (node: HastNode): void => {
      if (node.type === 'element' && node.tagName !== undefined) {
        const properties: Record<string, unknown> = node.properties ?? {};
        if (HEADING_TAGS.has(node.tagName) && node.position?.start?.line !== undefined) {
          node.properties = { ...properties, dataLine: node.position.start.line };
        } else if (node.tagName === 'pre') {
          const language: string | null = languageOf(node);
          if (language !== null) {
            const index: number = seen.get(language) ?? 0;
            seen.set(language, index + 1);
            node.properties = { ...properties, dataLanguage: language, dataBlockIndex: index };
          }
        }
      }
      for (const child of node.children ?? []) {
        visit(child);
      }
    };
    visit(tree);
  };
}
