// Kern der Mermaid-Verarbeitung. Ohne `import`, ohne React und ohne `document`: die Datei wird für die
// Artefakt-Betrachter einzeln übersetzt.

/** Was die Reparatur an einem Mermaid-Text geändert hat; je Art ein Satz im Hinweis unter dem Schaubild. */
export const MERMAID_REPAIRS = [
  'fence',
  'init',
  'nodeLabel',
  'edgeLabel',
  'endNode',
  'semicolon',
] as const;
export type MermaidRepair = (typeof MERMAID_REPAIRS)[number];

export interface RepairedMermaid {
  code: string;
  repairs: readonly MermaidRepair[];
}

export const REPAIRED_TITLE = 'Automatisch ausgebessert:';

const REPAIR_LABEL: Readonly<Record<MermaidRepair, string>> = {
  fence: 'Codeblock-Zaun entfernt',
  init: 'eigene Farb- und Themenvorgaben entfernt',
  nodeLabel: 'Knotentexte in Anführungszeichen gesetzt',
  edgeLabel: 'Kantentexte in Anführungszeichen gesetzt',
  endNode: 'Knoten „end“ in „endNode“ umbenannt',
  semicolon: 'Semikolon in Nachrichten ersetzt',
};

const FENCE_OPEN = /^\s*```\s*(mermaid)?\s*$/i;
const FENCE_CLOSE = /^\s*```\s*$/;
const INIT_DIRECTIVE = /%%\{[\s\S]*?\}%%[ \t]*\r?\n?/g;
const FLOWCHART_START = /^\s*(flowchart|graph)\b/;
const SEQUENCE_START = /^\s*sequenceDiagram\b/;
const FLOW_DIRECTIVE = /^\s*(classDef|class|style|linkStyle|click|%%)\b/;
const BLOCK_END = /^\s*end\s*;?\s*$/;
const SEQUENCE_KEYWORD =
  /^\s*(participant|actor|title|autonumber|%%|rect|loop|alt|else|opt|par|and|critical|break|end|box|activate|deactivate|create|destroy|links?|properties|details)\b/;
const NODE_ID = /^[A-Za-z0-9_]+/;
const WORD_CHAR = /\w/;
/** Hinter dem Ende einer Knotenform folgt Zeilenende, `;`, eine Kante, `&` oder `:::Klasse`. */
const AFTER_SHAPE = /^\s*($|;|-|=|\.|~|&|<|:::)/;
const NEEDS_QUOTES = /[()[\]{}|"]/;
const END_NODE = 'endNode';
const END_WORD = /\bend\b/g;

/** Öffnende und schließende Zeichen der Knotenformen, die längeren zuerst. */
const SHAPES: readonly (readonly [string, string])[] = [
  ['([', '])'],
  ['[[', ']]'],
  ['[(', ')]'],
  ['((', '))'],
  ['{{', '}}'],
  ['[/', '/]'],
  ['[\\', '\\]'],
  ['[', ']'],
  ['(', ')'],
  ['{', '}'],
];

function firstLine(code: string): string {
  return code.split('\n').find((line: string) => line.trim() !== '') ?? '';
}

/** Entfernt einen mitgelieferten Codeblock-Zaun, der nie zum Schaubild gehört. */
export function stripFence(code: string): RepairedMermaid {
  const lines: string[] = code.split('\n');
  const openIndex: number = lines.findIndex((line: string) => line.trim() !== '');
  if (openIndex < 0 || !FENCE_OPEN.test(lines[openIndex] ?? '')) {
    return { code, repairs: [] };
  }
  let inner: string[] = lines.slice(openIndex + 1);
  let closeIndex: number = inner.length - 1;
  while (closeIndex >= 0 && (inner[closeIndex] ?? '').trim() === '') {
    closeIndex -= 1;
  }
  if (closeIndex >= 0 && FENCE_CLOSE.test(inner[closeIndex] ?? '')) {
    inner = inner.slice(0, closeIndex);
  }
  return { code: inner.join('\n'), repairs: ['fence'] };
}

/** Entfernt `%%{init …}%%`-Köpfe, deren eigene Farben und Themen die Farben der App überschreiben würden. */
export function stripInit(code: string): RepairedMermaid {
  const withoutInit: string = code.replace(INIT_DIRECTIVE, '');
  return { code: withoutInit, repairs: withoutInit === code ? [] : ['init'] };
}

/** Setzt einen Knoten- oder Kantentext in Anführungszeichen, wenn er Zeichen enthält, die Mermaid sonst als Syntax
 *  liest. Ein schon gesetzter Text bleibt, wie er ist. */
function quoted(inner: string): string | null {
  const trimmed: string = inner.trim();
  const isQuoted: boolean = trimmed.length >= 2 && trimmed.startsWith('"') && trimmed.endsWith('"');
  if (isQuoted || !NEEDS_QUOTES.test(trimmed)) {
    return null;
  }
  return `"${trimmed.replace(/"/g, '#quot;')}"`;
}

/** Die Stelle des schließenden Zeichens, hinter dem die Zeile wie nach einem Knoten weitergeht; -1, wenn keine passt. */
function closeOf(line: string, from: number, close: string): number {
  let at: number = line.indexOf(close, from);
  while (at >= 0) {
    if (AFTER_SHAPE.test(line.slice(at + close.length))) {
      return at;
    }
    at = line.indexOf(close, at + 1);
  }
  return -1;
}

interface Scan {
  line: string;
  repairs: Set<MermaidRepair>;
}

/** Eine Zeile eines Flussdiagramms: Texte in Knotenformen und zwischen `|…|` werden bei Bedarf gesetzt, ein Knoten
 *  namens `end` (reserviertes Wort) heißt danach `endNode`. Text in Anführungszeichen wird übersprungen. */
function repairFlowLine(line: string): Scan {
  const repairs = new Set<MermaidRepair>();
  let out = '';
  let index = 0;
  while (index < line.length) {
    const char: string = line.charAt(index);
    if (char === '"' || char === '|') {
      const end: number = line.indexOf(char, index + 1);
      if (end < 0) {
        out += line.slice(index);
        break;
      }
      const inner: string = line.slice(index + 1, end);
      const fixed: string | null = char === '|' ? quoted(inner) : null;
      if (fixed !== null) {
        repairs.add('edgeLabel');
      }
      out += `${char}${fixed ?? inner}${char}`;
      index = end + 1;
      continue;
    }
    const isWordStart: boolean = index === 0 || !WORD_CHAR.test(line.charAt(index - 1));
    const id: string | undefined = isWordStart ? NODE_ID.exec(line.slice(index))?.[0] : undefined;
    if (id === undefined) {
      out += char;
      index += 1;
      continue;
    }
    let name: string = id;
    if (id === 'end') {
      name = END_NODE;
      repairs.add('endNode');
    }
    const shapeStart: number = index + id.length;
    index = shapeStart;
    out += name;
    for (const [open, close] of SHAPES) {
      if (!line.startsWith(open, shapeStart)) {
        continue;
      }
      const closeAt: number = closeOf(line, shapeStart + open.length, close);
      if (closeAt < 0) {
        continue;
      }
      const inner: string = line.slice(shapeStart + open.length, closeAt);
      const fixed: string | null = quoted(inner);
      if (fixed !== null) {
        repairs.add('nodeLabel');
      }
      out += `${open}${fixed ?? inner}${close}`;
      index = closeAt + close.length;
      break;
    }
  }
  return { line: out, repairs };
}

function repairFlowchart(lines: readonly string[]): RepairedMermaid {
  const repairs = new Set<MermaidRepair>();
  const scanned: string[] = lines.map((line: string, position: number) => {
    if (position === 0 || FLOW_DIRECTIVE.test(line) || BLOCK_END.test(line)) {
      return line;
    }
    const scan: Scan = repairFlowLine(line);
    scan.repairs.forEach((repair: MermaidRepair) => repairs.add(repair));
    return scan.line;
  });
  if (!repairs.has('endNode')) {
    return { code: scanned.join('\n'), repairs: [...repairs] };
  }
  // Der umbenannte Knoten muss auch in `class`, `style` und `click` so heißen.
  const renamed: string[] = scanned.map((line: string) =>
    FLOW_DIRECTIVE.test(line) ? line.replace(END_WORD, END_NODE) : line,
  );
  return { code: renamed.join('\n'), repairs: [...repairs] };
}

/** Sequenzdiagramm: ein `;` im Text einer Nachricht oder Notiz beendet sonst die Anweisung. */
function repairSequence(lines: readonly string[]): RepairedMermaid {
  const out: string[] = lines.map((line: string, position: number) => {
    const colon: number = line.indexOf(':');
    if (position === 0 || colon < 0 || SEQUENCE_KEYWORD.test(line)) {
      return line;
    }
    return `${line.slice(0, colon + 1)}${line.slice(colon + 1).replace(/;/g, '#59;')}`;
  });
  const isRepaired: boolean = out.some((line: string, index: number) => line !== lines[index]);
  return { code: out.join('\n'), repairs: isRepaired ? ['semicolon'] : [] };
}

/** Bessert die bekannten Schreibfehler aus, an denen Mermaid scheitert. Läuft erst, wenn das Original nicht lesbar
 *  war, damit ein lesbares Schaubild nie verändert wird. */
export function repairSyntax(code: string): RepairedMermaid {
  const lines: string[] = code.split('\n');
  const start: number = lines.findIndex((line: string) => line.trim() !== '');
  const head: string[] = lines.slice(0, Math.max(start, 0));
  const body: string[] = lines.slice(Math.max(start, 0));
  let repaired: RepairedMermaid = { code, repairs: [] };
  if (FLOWCHART_START.test(firstLine(code))) {
    repaired = repairFlowchart(body);
  } else if (SEQUENCE_START.test(firstLine(code))) {
    repaired = repairSequence(body);
  } else {
    return repaired;
  }
  return { code: [...head, repaired.code].join('\n'), repairs: repaired.repairs };
}

/** Die Ausbesserungen eines Schaubilds als ein Satz, ohne Wiederholungen. */
export function repairsText(repairs: readonly MermaidRepair[]): string {
  return [...new Set(repairs)].map((repair: MermaidRepair) => REPAIR_LABEL[repair]).join(', ');
}

/** Der Teil von Mermaid, den das Zeichnen braucht. */
export interface MermaidRenderer {
  render(id: string, code: string): Promise<{ svg: string }>;
}

export interface DrawnMermaid {
  svg: string;
  repairs: readonly MermaidRepair[];
}

/** Zeichnet das Original; ist es nicht lesbar, die ausgebesserte Fassung. Scheitert auch die, gilt der Fehler des
 *  Originals, weil er auf die Stelle im Text zeigt, die der Agent geschrieben hat. `removeStrays` räumt die
 *  Hilfselemente weg, die Mermaid bei einem Fehler liegen lässt. */
export async function renderWithRepair(
  renderer: MermaidRenderer,
  code: string,
  nextId: () => string,
  removeStrays: (id: string) => void,
): Promise<DrawnMermaid> {
  const id: string = nextId();
  try {
    const result = await renderer.render(id, code);
    return { svg: result.svg, repairs: [] };
  } catch (reason: unknown) {
    removeStrays(id);
    const repaired: RepairedMermaid = repairSyntax(code);
    if (repaired.repairs.length === 0) {
      throw reason;
    }
    const retryId: string = nextId();
    try {
      const result = await renderer.render(retryId, repaired.code);
      return { svg: result.svg, repairs: repaired.repairs };
    } catch {
      removeStrays(retryId);
      throw reason;
    }
  }
}
