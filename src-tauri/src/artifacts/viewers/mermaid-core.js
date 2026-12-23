// Erzeugt aus src/lib/mermaidCore.ts mit „pnpm viewers“ — nicht von Hand ändern.
(function () {
const exports = {};
"use strict";
// Kern der Mermaid-Verarbeitung. Ohne `import`, ohne React und ohne `document`: die Datei wird für die
// Artefakt-Betrachter einzeln übersetzt.
Object.defineProperty(exports, "__esModule", { value: true });
exports.REPAIRED_TITLE = exports.MERMAID_REPAIRS = void 0;
exports.stripFence = stripFence;
exports.stripInit = stripInit;
exports.repairSyntax = repairSyntax;
exports.repairsText = repairsText;
exports.renderWithRepair = renderWithRepair;
/** Was die Reparatur an einem Mermaid-Text geändert hat; je Art ein Satz im Hinweis unter dem Schaubild. */
exports.MERMAID_REPAIRS = [
    'fence',
    'init',
    'nodeLabel',
    'edgeLabel',
    'endNode',
    'semicolon',
];
exports.REPAIRED_TITLE = 'Automatisch ausgebessert:';
const REPAIR_LABEL = {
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
const SEQUENCE_KEYWORD = /^\s*(participant|actor|title|autonumber|%%|rect|loop|alt|else|opt|par|and|critical|break|end|box|activate|deactivate|create|destroy|links?|properties|details)\b/;
const NODE_ID = /^[A-Za-z0-9_]+/;
const WORD_CHAR = /\w/;
/** Hinter dem Ende einer Knotenform folgt Zeilenende, `;`, eine Kante, `&` oder `:::Klasse`. */
const AFTER_SHAPE = /^\s*($|;|-|=|\.|~|&|<|:::)/;
const NEEDS_QUOTES = /[()[\]{}|"]/;
const END_NODE = 'endNode';
const END_WORD = /\bend\b/g;
/** Öffnende und schließende Zeichen der Knotenformen, die längeren zuerst. */
const SHAPES = [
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
function firstLine(code) {
    return code.split('\n').find((line) => line.trim() !== '') ?? '';
}
/** Entfernt einen mitgelieferten Codeblock-Zaun, der nie zum Schaubild gehört. */
function stripFence(code) {
    const lines = code.split('\n');
    const openIndex = lines.findIndex((line) => line.trim() !== '');
    if (openIndex < 0 || !FENCE_OPEN.test(lines[openIndex] ?? '')) {
        return { code, repairs: [] };
    }
    let inner = lines.slice(openIndex + 1);
    let closeIndex = inner.length - 1;
    while (closeIndex >= 0 && (inner[closeIndex] ?? '').trim() === '') {
        closeIndex -= 1;
    }
    if (closeIndex >= 0 && FENCE_CLOSE.test(inner[closeIndex] ?? '')) {
        inner = inner.slice(0, closeIndex);
    }
    return { code: inner.join('\n'), repairs: ['fence'] };
}
/** Entfernt `%%{init …}%%`-Köpfe, deren eigene Farben und Themen die Farben der App überschreiben würden. */
function stripInit(code) {
    const withoutInit = code.replace(INIT_DIRECTIVE, '');
    return { code: withoutInit, repairs: withoutInit === code ? [] : ['init'] };
}
/** Setzt einen Knoten- oder Kantentext in Anführungszeichen, wenn er Zeichen enthält, die Mermaid sonst als Syntax
 *  liest. Ein schon gesetzter Text bleibt, wie er ist. */
function quoted(inner) {
    const trimmed = inner.trim();
    const isQuoted = trimmed.length >= 2 && trimmed.startsWith('"') && trimmed.endsWith('"');
    if (isQuoted || !NEEDS_QUOTES.test(trimmed)) {
        return null;
    }
    return `"${trimmed.replace(/"/g, '#quot;')}"`;
}
/** Die Stelle des schließenden Zeichens, hinter dem die Zeile wie nach einem Knoten weitergeht; -1, wenn keine passt. */
function closeOf(line, from, close) {
    let at = line.indexOf(close, from);
    while (at >= 0) {
        if (AFTER_SHAPE.test(line.slice(at + close.length))) {
            return at;
        }
        at = line.indexOf(close, at + 1);
    }
    return -1;
}
/** Eine Zeile eines Flussdiagramms: Texte in Knotenformen und zwischen `|…|` werden bei Bedarf gesetzt, ein Knoten
 *  namens `end` (reserviertes Wort) heißt danach `endNode`. Text in Anführungszeichen wird übersprungen. */
function repairFlowLine(line) {
    const repairs = new Set();
    let out = '';
    let index = 0;
    while (index < line.length) {
        const char = line.charAt(index);
        if (char === '"' || char === '|') {
            const end = line.indexOf(char, index + 1);
            if (end < 0) {
                out += line.slice(index);
                break;
            }
            const inner = line.slice(index + 1, end);
            const fixed = char === '|' ? quoted(inner) : null;
            if (fixed !== null) {
                repairs.add('edgeLabel');
            }
            out += `${char}${fixed ?? inner}${char}`;
            index = end + 1;
            continue;
        }
        const isWordStart = index === 0 || !WORD_CHAR.test(line.charAt(index - 1));
        const id = isWordStart ? NODE_ID.exec(line.slice(index))?.[0] : undefined;
        if (id === undefined) {
            out += char;
            index += 1;
            continue;
        }
        let name = id;
        if (id === 'end') {
            name = END_NODE;
            repairs.add('endNode');
        }
        const shapeStart = index + id.length;
        index = shapeStart;
        out += name;
        for (const [open, close] of SHAPES) {
            if (!line.startsWith(open, shapeStart)) {
                continue;
            }
            const closeAt = closeOf(line, shapeStart + open.length, close);
            if (closeAt < 0) {
                continue;
            }
            const inner = line.slice(shapeStart + open.length, closeAt);
            const fixed = quoted(inner);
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
function repairFlowchart(lines) {
    const repairs = new Set();
    const scanned = lines.map((line, position) => {
        if (position === 0 || FLOW_DIRECTIVE.test(line) || BLOCK_END.test(line)) {
            return line;
        }
        const scan = repairFlowLine(line);
        scan.repairs.forEach((repair) => repairs.add(repair));
        return scan.line;
    });
    if (!repairs.has('endNode')) {
        return { code: scanned.join('\n'), repairs: [...repairs] };
    }
    // Der umbenannte Knoten muss auch in `class`, `style` und `click` so heißen.
    const renamed = scanned.map((line) => FLOW_DIRECTIVE.test(line) ? line.replace(END_WORD, END_NODE) : line);
    return { code: renamed.join('\n'), repairs: [...repairs] };
}
/** Sequenzdiagramm: ein `;` im Text einer Nachricht oder Notiz beendet sonst die Anweisung. */
function repairSequence(lines) {
    const out = lines.map((line, position) => {
        const colon = line.indexOf(':');
        if (position === 0 || colon < 0 || SEQUENCE_KEYWORD.test(line)) {
            return line;
        }
        return `${line.slice(0, colon + 1)}${line.slice(colon + 1).replace(/;/g, '#59;')}`;
    });
    const isRepaired = out.some((line, index) => line !== lines[index]);
    return { code: out.join('\n'), repairs: isRepaired ? ['semicolon'] : [] };
}
/** Bessert die bekannten Schreibfehler aus, an denen Mermaid scheitert. Läuft erst, wenn das Original nicht lesbar
 *  war, damit ein lesbares Schaubild nie verändert wird. */
function repairSyntax(code) {
    const lines = code.split('\n');
    const start = lines.findIndex((line) => line.trim() !== '');
    const head = lines.slice(0, Math.max(start, 0));
    const body = lines.slice(Math.max(start, 0));
    let repaired = { code, repairs: [] };
    if (FLOWCHART_START.test(firstLine(code))) {
        repaired = repairFlowchart(body);
    }
    else if (SEQUENCE_START.test(firstLine(code))) {
        repaired = repairSequence(body);
    }
    else {
        return repaired;
    }
    return { code: [...head, repaired.code].join('\n'), repairs: repaired.repairs };
}
/** Die Ausbesserungen eines Schaubilds als ein Satz, ohne Wiederholungen. */
function repairsText(repairs) {
    return [...new Set(repairs)].map((repair) => REPAIR_LABEL[repair]).join(', ');
}
/** Zeichnet das Original; ist es nicht lesbar, die ausgebesserte Fassung. Scheitert auch die, gilt der Fehler des
 *  Originals, weil er auf die Stelle im Text zeigt, die der Agent geschrieben hat. `removeStrays` räumt die
 *  Hilfselemente weg, die Mermaid bei einem Fehler liegen lässt. */
async function renderWithRepair(renderer, code, nextId, removeStrays) {
    const id = nextId();
    try {
        const result = await renderer.render(id, code);
        return { svg: result.svg, repairs: [] };
    }
    catch (reason) {
        removeStrays(id);
        const repaired = repairSyntax(code);
        if (repaired.repairs.length === 0) {
            throw reason;
        }
        const retryId = nextId();
        try {
            const result = await renderer.render(retryId, repaired.code);
            return { svg: result.svg, repairs: repaired.repairs };
        }
        catch {
            removeStrays(retryId);
            throw reason;
        }
    }
}
window.mermaidCore = exports;
})();
