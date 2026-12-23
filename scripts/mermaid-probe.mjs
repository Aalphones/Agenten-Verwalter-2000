// Fährt die Fallliste `src-tauri/src/report/mermaid_cases.txt` gegen die erzeugte Kopie des
// Mermaid-Kerns (ADR 077). Verglichen wird die Spalte `zeichnen`; die Spalte `kern` prüft die
// Rust-Probe `mermaid-probe`. Aufruf: `node scripts/mermaid-probe.mjs`
import { readFileSync } from 'node:fs';
import vm from 'node:vm';
import mermaid from '../node_modules/mermaid/dist/mermaid.core.mjs';

const CASES_URL = new URL('../src-tauri/src/report/mermaid_cases.txt', import.meta.url);
const CORE_URL = new URL('../src-tauri/src/artifacts/viewers/mermaid-core.js', import.meta.url);
const HEADER = /^=== (.+?) \| .*zeichnen: (lesbar|ausgebessert|kaputt)\s*$/;
// Ohne Browser endet ein erfolgreiches Einlesen mit genau diesem Fehler.
const READ_WITHOUT_DOM = 'DOMPurify.addHook is not a function';

const context = { window: {} };
vm.runInNewContext(readFileSync(CORE_URL, 'utf8'), context);
const core = context.window.mermaidCore;

const cases = [];
for (const line of readFileSync(CASES_URL, 'utf8').split(/\r?\n/)) {
  if (line.startsWith('=== ')) {
    const header = HEADER.exec(line);
    if (header === null) throw new Error(`Kopfzeile ohne gültiges „zeichnen:“: ${line}`);
    cases.push({ name: header[1], expected: header[2], lines: [] });
  } else {
    cases.at(-1)?.lines.push(line);
  }
}
if (cases.length === 0) throw new Error('Keine Fälle gefunden.');

let deviations = 0;
for (const [index, testCase] of cases.entries()) {
  const source = testCase.lines.join('\n').trimEnd();
  const code = core.stripInit(core.stripFence(source).code).code;
  const repaired = core.repairSyntax(code);
  // Erst das Original, dann die ausgebesserte Fassung; der erste lesbare Versuch zählt.
  const attempts = [{ verdict: 'lesbar', code }];
  if (repaired.repairs.length > 0) attempts.push({ verdict: 'ausgebessert', code: repaired.code });
  let actual = 'kaputt';
  for (const attempt of attempts) {
    const isReadable = await mermaid.parse(attempt.code).then(
      () => true,
      (error) => String(error?.message ?? error).includes(READ_WITHOUT_DOM),
    );
    if (isReadable) {
      actual = attempt.verdict;
      break;
    }
  }
  if (actual !== testCase.expected) deviations += 1;
  console.log(`[${index + 1}/${cases.length}] ${testCase.name}: soll ${testCase.expected} ist ${actual}`);
}
console.log(`${deviations} Abweichungen`);
process.exitCode = deviations === 0 ? 0 : 1;
