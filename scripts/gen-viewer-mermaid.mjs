// Erzeugt die Kopie des Mermaid-Kerns für die Artefakt-Betrachter (ADR 077). Mit `--check` wird nur
// verglichen: die Prüfkette scheitert, wenn die eingecheckte Kopie nicht zur Quelle passt.
import { readFileSync, writeFileSync } from 'node:fs';
import ts from 'typescript';

const SOURCE_URL = new URL('../src/lib/mermaidCore.ts', import.meta.url);
const TARGET_URL = new URL('../src-tauri/src/artifacts/viewers/mermaid-core.js', import.meta.url);
const HEADER = '// Erzeugt aus src/lib/mermaidCore.ts mit „pnpm viewers“ — nicht von Hand ändern.';

const { outputText } = ts.transpileModule(readFileSync(SOURCE_URL, 'utf8'), {
  compilerOptions: {
    module: ts.ModuleKind.CommonJS,
    target: ts.ScriptTarget.ES2020,
    removeComments: false,
    newLine: ts.NewLineKind.LineFeed,
  },
});
const generated = [
  HEADER,
  '(function () {',
  'const exports = {};',
  outputText.trimEnd(),
  'window.mermaidCore = exports;',
  '})();',
  '',
]
  .join('\n')
  .replaceAll('\r\n', '\n');

if (process.argv.includes('--check')) {
  let current = '';
  try {
    current = readFileSync(TARGET_URL, 'utf8').replaceAll('\r\n', '\n');
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  if (current !== generated) {
    console.error('mermaid-core.js ist veraltet — pnpm viewers ausführen.');
    process.exitCode = 1;
  }
} else {
  writeFileSync(TARGET_URL, generated);
}
