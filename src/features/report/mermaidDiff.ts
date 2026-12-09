import { resolveColorTokens } from '@/features/report/cssColors';
import type { DiagramMode } from '@/stores/report';

/** Zeile mit Marker: `+ ` neu, `- ` entfällt, `~ ` geändert, davor beliebig Einrückung. */
const MARKER_LINE = /^(\s*)([+~-]) (.*)$/;
const HEX_COLOR = /^#([0-9a-f]{6})$/i;
const HEX_CHANNELS = 2;

type DiffKind = 'add' | 'del' | 'chg';

const KIND_OF: Readonly<Record<string, DiffKind>> = { '+': 'add', '-': 'del', '~': 'chg' };

/** Farben der drei Arten; aus den Tokens der App gelesen, damit Hell und Dunkel stimmen. */
export type DiffColors = Readonly<Record<DiffKind, string>>;

const COLOR_TOKENS: Readonly<Record<DiffKind, string>> = {
  add: '--color-status-completed',
  del: '--color-status-error',
  chg: '--color-status-waiting',
};

/** Deckkraft der Füllung eines Knotens bzw. des Streifens einer Sequenz-Nachricht. */
const FILL_ALPHA: Readonly<Record<DiffKind, number>> = { add: 0.18, del: 0.12, chg: 0.16 };
const RECT_ALPHA = 0.16;
const DASHED = 'stroke-dasharray:5 3';

/** Ausgerechnet wie die übrigen Schaubild-Farben; nur `#rrggbb` bekommt in `withAlpha` eine Deckkraft. Ein nicht
 *  ausrechenbares Token bleibt beim Wert der Variable. */
export function readDiffColors(): DiffColors {
  const resolved: Partial<Record<DiffKind, string>> = resolveColorTokens(COLOR_TOKENS);
  const style: CSSStyleDeclaration = getComputedStyle(document.documentElement);
  const read = (kind: DiffKind): string =>
    resolved[kind] ?? style.getPropertyValue(COLOR_TOKENS[kind]).trim();
  return { add: read('add'), del: read('del'), chg: read('chg') };
}

/** Farbe mit Deckkraft. `#rrggbbaa` für `classDef` (dort trennen Kommas die Eigenschaften), `rgba(…)` für `rect`.
 *  Ein Wert, der kein `#rrggbb` ist, bleibt unverändert und ohne Deckkraft. */
function withAlpha(color: string, alpha: number, form: 'hex8' | 'rgba'): string {
  const match: RegExpMatchArray | null = HEX_COLOR.exec(color);
  const digits: string | undefined = match?.[1];
  if (digits === undefined) {
    return color;
  }
  if (form === 'hex8') {
    return `#${digits}${Math.round(alpha * 255)
      .toString(16)
      .padStart(2, '0')}`;
  }
  const channels: number[] = [0, 2, 4].map((start: number) =>
    parseInt(digits.slice(start, start + HEX_CHANNELS), 16),
  );
  return `rgba(${channels.join(',')},${String(alpha)})`;
}

/** Hat der Mermaid-Text mindestens eine Zeile mit Marker? Nur dann gibt es Unterschied, Vorher und Nachher. */
export function hasDiff(code: string): boolean {
  return code.split('\n').some((line: string) => MARKER_LINE.test(line));
}

interface ParsedLine {
  body: string;
  kind: DiffKind | null;
  marker: string | null;
}

function parseLine(line: string): ParsedLine {
  const match: RegExpExecArray | null = MARKER_LINE.exec(line);
  if (match === null) {
    return { body: line, kind: null, marker: null };
  }
  const marker: string = match[2] ?? '';
  return { body: `${match[1] ?? ''}${match[3] ?? ''}`, kind: KIND_OF[marker] ?? null, marker };
}

function isDropped(marker: string | null, mode: DiagramMode): boolean {
  return (mode === 'before' && marker === '+') || (mode === 'after' && marker === '-');
}

/** Sequenzdiagramm: gefärbte Nachrichten als `rect`-Block um die zusammenhängenden Zeilen einer Art. */
function sequenceView(lines: readonly ParsedLine[], mode: DiagramMode, colors: DiffColors): string {
  const out: string[] = [];
  let open: DiffKind | null = null;
  for (const line of lines) {
    if (isDropped(line.marker, mode)) {
      continue;
    }
    const kind: DiffKind | null = mode === 'diff' ? line.kind : null;
    if (kind !== open) {
      if (open !== null) {
        out.push('  end');
      }
      if (kind !== null) {
        out.push(`  rect ${withAlpha(colors[kind], RECT_ALPHA, 'rgba')}`);
      }
      open = kind;
    }
    out.push(line.body);
  }
  if (open !== null) {
    out.push('  end');
  }
  return out.join('\n');
}

const DIRECTIVE_LINE = /^\s*(classDef|class|click|style|linkStyle|%%)/;
const CLICK_LINE = /^\s*click/;
const EDGE_TOKEN = /--|==|-\./;
const NODE_AFTER_EDGE = /([A-Za-z_]\w*)\s*\[\]/g;
const LEADING_NODE = /^([A-Za-z_]\w*)/;

/** Text ohne Beschriftungen, damit Pfeile und Knoten-IDs der Zeile sichtbar bleiben. */
function stripLabels(body: string): string {
  return body.replace(/"[^"]*"|\[[^\]]*\]|\{[^}]*\}|\([^)]*\)/g, '[]');
}

function nodesOfLine(bare: string, isEdge: boolean): string[] {
  if (isEdge) {
    return [...bare.matchAll(NODE_AFTER_EDGE)].flatMap((found: RegExpMatchArray) =>
      found[1] === undefined ? [] : [found[1]],
    );
  }
  const id: string | undefined = LEADING_NODE.exec(bare.trim())?.[1];
  return id === undefined ? [] : [id];
}

/** Die Klasse einer Art in den Farben der App; dieselbe Zeile für eigene Marker und für Klassen, die ein Agent selbst
 *  `add`, `del` oder `chg` nennt. */
function classDefLine(kind: DiffKind, colors: DiffColors): string {
  const fill: string = withAlpha(colors[kind], FILL_ALPHA[kind], 'hex8');
  return `  classDef ${kind} fill:${fill},stroke:${colors[kind]},stroke-width:2px${kind === 'del' ? `,${DASHED}` : ''}`;
}

const CLASS_DEF_LINE = /^\s*classDef\s+(\S+)\s+(.*)$/;
const FILL_VALUE = /(?:^|,)\s*fill\s*:\s*(#[0-9a-f]{3,8})\b/i;
const HAS_TEXT_COLOR = /(?:^|,)\s*color\s*:/i;
const DARK_TEXT = '#1f1f1f';
const LIGHT_TEXT = '#f5f5f5';
/** Ab dieser Helligkeit (0 bis 1) ist eine Füllung hell genug für dunkle Schrift. */
const LIGHT_FILL = 0.55;
/** Unter dieser Deckkraft scheint der Hintergrund durch, die Schrift des Themas passt dann. */
const OPAQUE_ENOUGH = 0.5;

/** Relative Helligkeit und Deckkraft einer Hex-Farbe (`#rgb`, `#rrggbb`, `#rrggbbaa`); null, wenn nicht lesbar. */
function fillOf(hex: string): { light: number; alpha: number } | null {
  let digits: string = hex.slice(1);
  if (digits.length === 3 || digits.length === 4) {
    digits = digits.replace(/./g, (digit: string) => digit + digit);
  }
  if (digits.length !== 6 && digits.length !== 8) {
    return null;
  }
  const [red, green, blue] = [0, 2, 4].map(
    (start: number) => parseInt(digits.slice(start, start + HEX_CHANNELS), 16) / 255,
  );
  const alpha: number = digits.length === 8 ? parseInt(digits.slice(6), 16) / 255 : 1;
  return { light: 0.2126 * (red ?? 0) + 0.7152 * (green ?? 0) + 0.0722 * (blue ?? 0), alpha };
}

/** Macht Klassen, die der Agent selbst schreibt, im Thema lesbar: `add`, `del` und `chg` bekommen die Farben der App;
 *  jede andere Klasse mit deckender Füllung, aber ohne Schriftfarbe, bekommt eine Schrift, die sich von der Füllung
 *  abhebt. Ohne das steht die helle Schrift des dunklen Themas auf einer hellen Füllung. */
export function readableClasses(code: string, colors: DiffColors = readDiffColors()): string {
  return code
    .split('\n')
    .map((line: string): string => {
      const match: RegExpExecArray | null = CLASS_DEF_LINE.exec(line);
      const name: string | undefined = match?.[1];
      const style: string | undefined = match?.[2];
      if (name === undefined || style === undefined) {
        return line;
      }
      if (name === 'add' || name === 'del' || name === 'chg') {
        return classDefLine(name, colors);
      }
      const fill: string | undefined = FILL_VALUE.exec(style)?.[1];
      const parsed = fill === undefined ? null : fillOf(fill);
      if (parsed === null || parsed.alpha < OPAQUE_ENOUGH || HAS_TEXT_COLOR.test(style)) {
        return line;
      }
      return `${line.trimEnd()},color:${parsed.light >= LIGHT_FILL ? DARK_TEXT : LIGHT_TEXT}`;
    })
    .join('\n');
}

function styleLines(
  nodes: Readonly<Record<DiffKind, ReadonlySet<string>>>,
  edges: readonly (readonly [number, DiffKind])[],
  colors: DiffColors,
): string[] {
  const out: string[] = [
    classDefLine('add', colors),
    classDefLine('del', colors),
    classDefLine('chg', colors),
  ];
  for (const kind of ['add', 'del', 'chg'] as const) {
    if (nodes[kind].size > 0) {
      out.push(`  class ${[...nodes[kind]].join(',')} ${kind}`);
    }
  }
  for (const [index, kind] of edges) {
    out.push(
      `  linkStyle ${String(index)} stroke:${colors[kind]},stroke-width:2px${kind === 'del' ? `,${DASHED}` : ''}`,
    );
  }
  return out;
}

/** Flussdiagramm: Knoten per `classDef`/`class`, Kanten per `linkStyle` (Index = Reihenfolge der Kantenzeilen). */
function flowchartView(
  lines: readonly ParsedLine[],
  mode: DiagramMode,
  colors: DiffColors,
): string {
  const out: string[] = [];
  const nodes: Record<DiffKind, Set<string>> = {
    add: new Set<string>(),
    del: new Set<string>(),
    chg: new Set<string>(),
  };
  const edges: [number, DiffKind][] = [];
  let edgeCount = 0;
  for (const line of lines) {
    if (isDropped(line.marker, mode)) {
      continue;
    }
    const kind: DiffKind | null = mode === 'diff' ? line.kind : null;
    const bare: string = stripLabels(line.body);
    const isEdge: boolean = EDGE_TOKEN.test(bare) && !DIRECTIVE_LINE.test(bare);
    if (kind !== null && !CLICK_LINE.test(bare)) {
      nodesOfLine(bare, isEdge).forEach((id: string) => nodes[kind].add(id));
    }
    if (isEdge) {
      if (kind !== null) {
        edges.push([edgeCount, kind]);
      }
      edgeCount += 1;
    }
    out.push(line.body);
  }
  if (mode === 'diff') {
    out.push(...styleLines(nodes, edges, colors));
  }
  return out.join('\n');
}

/** Der Mermaid-Text in einer der drei Ansichten. Vorher lässt `+ `-Zeilen weg, Nachher lässt `- `-Zeilen weg, beide
 *  entfernen die Marker; Unterschied behält alle Zeilen und färbt sie. */
export function mermaidView(
  code: string,
  mode: DiagramMode,
  colors: DiffColors = readDiffColors(),
): string {
  const lines: ParsedLine[] = code.split('\n').map(parseLine);
  const first: string = code.split('\n')[0] ?? '';
  if (/^\s*sequenceDiagram/.test(first)) {
    return sequenceView(lines, mode, colors);
  }
  return flowchartView(lines, mode, colors);
}
