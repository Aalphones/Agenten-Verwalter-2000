const SKILLS_DIR = 'skills';
const MIRRORED_FILE_DIRS: readonly string[] = ['commands', 'output-styles'];
const RULES_FILE = 'claude.md';
const MARKDOWN_SUFFIX = '.md';
/** Ein Skill-Ordner wird ganz gespiegelt: `skills/<Name>/…`. */
const SKILL_FILE_MIN_PARTS = 3;

/** Ob Spiegeln diese Datei nach `~\.claude` kopiert. Dieselbe Regel wie `entry_of` in
 *  `src-tauri/src/environment/mirror.rs` — Änderungen dort hier nachziehen. */
export function isMirroredPath(path: string): boolean {
  const parts: string[] = path.toLowerCase().split('/');
  const [top = '', second = ''] = parts;
  if (top === SKILLS_DIR) {
    return parts.length >= SKILL_FILE_MIN_PARTS;
  }
  if (parts.length === 2 && MIRRORED_FILE_DIRS.includes(top)) {
    return second.endsWith(MARKDOWN_SUFFIX) && second.length > MARKDOWN_SUFFIX.length;
  }
  return parts.length === 1 && top === RULES_FILE;
}

export function fileNameOf(path: string): string {
  return path.slice(path.lastIndexOf('/') + 1);
}

/** Die Endung klein und ohne Punkt; leer ohne Endung. */
export function extensionOf(path: string): string {
  const name: string = fileNameOf(path);
  const dot: number = name.lastIndexOf('.');
  return dot < 0 ? '' : name.slice(dot + 1).toLowerCase();
}

export type FileKindTone = 'text' | 'web' | 'code' | 'data' | 'muted' | 'error';

export interface FileKind {
  label: string;
  tone: FileKindTone;
}

const OTHER_KIND: FileKind = { label: '…', tone: 'muted' };

const FILE_KINDS: Readonly<Record<string, FileKind>> = {
  md: { label: 'MD', tone: 'text' },
  html: { label: 'HTM', tone: 'web' },
  htm: { label: 'HTM', tone: 'web' },
  css: { label: 'CSS', tone: 'web' },
  js: { label: 'JS', tone: 'code' },
  mjs: { label: 'JS', tone: 'code' },
  cjs: { label: 'JS', tone: 'code' },
  py: { label: 'PY', tone: 'code' },
  ps1: { label: 'PS', tone: 'code' },
  cmd: { label: 'CMD', tone: 'code' },
  bat: { label: 'CMD', tone: 'code' },
  yaml: { label: 'YML', tone: 'data' },
  yml: { label: 'YML', tone: 'data' },
  json: { label: '{}', tone: 'data' },
  xml: { label: 'XML', tone: 'data' },
  txt: { label: 'TXT', tone: 'muted' },
  png: { label: 'IMG', tone: 'muted' },
  jpg: { label: 'IMG', tone: 'muted' },
  jpeg: { label: 'IMG', tone: 'muted' },
  gif: { label: 'IMG', tone: 'muted' },
  webp: { label: 'IMG', tone: 'muted' },
  svg: { label: 'IMG', tone: 'muted' },
  pdf: { label: 'PDF', tone: 'error' },
};

/** Spiegelt `EDITABLE_EXTENSIONS` aus `src-tauri/src/vault/edit.rs` — Änderungen dort hier
 *  nachziehen. */
const EDITABLE_EXTENSIONS: ReadonlySet<string> = new Set(
  (
    'md txt html htm css js mjs cjs ts tsx jsx json yaml yml xml svg py cmd bat ps1 sh toml csv ' +
    'ini cfg'
  ).split(' '),
);

const FORBIDDEN_NAME_CHARS = /[\\/:*?"<>|]/;
const NEW_NAME_HINT = 'Mit Endung: .md, .html, .css, .js, .py, .yaml …';
export const NAME_TAKEN_TEXT = 'Gibt es schon — öffne sie im Baum.';

export interface NewNameCheck {
  /** `empty`: noch nichts getippt; nur `valid` lässt sich anlegen. */
  state: 'empty' | 'invalid' | 'valid';
  /** Der Satz unter dem Feld. */
  message: string;
}

function nameProblem(path: string, name: string, existingPaths: readonly string[]): string | null {
  if (FORBIDDEN_NAME_CHARS.test(name)) {
    return 'Ohne \\ / : * ? " < > |';
  }
  if (name.startsWith('.')) {
    return 'Dateien mit Punkt am Anfang liest die Bibliothek nicht.';
  }
  const extension: string = extensionOf(name);
  if (extension === '') {
    return 'Endung fehlt, z. B. .md';
  }
  if (!EDITABLE_EXTENSIONS.has(extension)) {
    return `.${extension} bearbeitet der Verwalter nicht.`;
  }
  // Windows unterscheidet Groß und Klein nicht.
  const wanted: string = path.toLowerCase();
  if (existingPaths.some((existing: string) => existing.toLowerCase() === wanted)) {
    return NAME_TAKEN_TEXT;
  }
  return null;
}

/** Prüft den Namen einer neuen Datei beim Tippen; `name` kommt ohne Leerzeichen am Rand. Die
 *  Schreibgrenze selbst zieht der Kern; was er ablehnt, zeigt der Dialog mit seinem Satz. */
export function validateNewName(
  folder: string,
  name: string,
  existingPaths: readonly string[],
): NewNameCheck {
  if (name === '') {
    return { state: 'empty', message: NEW_NAME_HINT };
  }
  const path = `${folder}/${name}`;
  const problem: string | null = nameProblem(path, name, existingPaths);
  if (problem !== null) {
    return { state: 'invalid', message: problem };
  }
  return { state: 'valid', message: `Wird angelegt als ${path}` };
}

/** Das Typkürzel vor einem Dateinamen. */
export function fileKindLabel(path: string): FileKind {
  return FILE_KINDS[extensionOf(path)] ?? OTHER_KIND;
}

const PAGE_EXTENSIONS: readonly string[] = ['html', 'htm'];

/** Endungen, für die der Artefakt-Server eine Betrachter-Seite hat: die Typen aus `kind_of`
 *  (`src-tauri/src/artifacts/mod.rs`), für die `viewers::page` etwas liefert. */
const VIEWER_EXTENSIONS: ReadonlySet<string> = new Set(
  (
    'md markdown json jsonl ndjson yaml yml toml ini env xml csv tsv txt log diff patch mmd mermaid ' +
    'png jpg jpeg gif webp avif svg ico mp4 webm mp3 wav ogg m4a pdf ' +
    'ts tsx js jsx mjs py rs go kt java cs sql sh ps1 bat cmd css scss c cpp h rb php swift'
  ).split(' '),
);

/** `page`: die Datei selbst ist eine Seite; `viewer`: Betrachter-Seite (`?view=1`); `null`: der
 *  Typ hat keine Ansicht. */
export type PreviewMode = 'page' | 'viewer' | null;

export function previewModeOf(path: string): PreviewMode {
  const extension: string = extensionOf(path);
  if (PAGE_EXTENSIONS.includes(extension)) {
    return 'page';
  }
  return VIEWER_EXTENSIONS.has(extension) ? 'viewer' : null;
}
