import type { ModelOption } from '@/lib/labels';

interface ModelVersion {
  family: string;
  version: readonly number[];
}

interface ModelGroups {
  current: ModelOption[];
  older: ModelOption[];
}

const CLAUDE_ALIAS = /^(opus|sonnet|haiku|fable)(\[1m\])?$/;
const CLAUDE_VERSION =
  /^claude-(opus|sonnet|haiku|fable)-(\d+)(?:-(\d{1,2}))?(?:-(\d{8}))?(\[1m\])?$/;
const CLAUDE_LEGACY_VERSION =
  /^claude-(\d+)(?:-(\d{1,2}))?-(opus|sonnet|haiku|fable)(?:-(\d{8}))?(\[1m\])?$/;
const CODEX_VERSION = /^(gpt)-(\d+(?:\.\d+)*)(-[a-z][a-z0-9]*(?:-[a-z][a-z0-9]*)*)?$/;

function claudeVersion(id: string): ModelVersion | null {
  const alias = CLAUDE_ALIAS.exec(id);
  if (alias !== null) {
    return { family: alias[0], version: [Infinity] };
  }
  const current = CLAUDE_VERSION.exec(id);
  if (current?.[1] !== undefined) {
    const [, family, major, minor = '0', date = '0', variant = ''] = current;
    return { family: `${family}${variant}`, version: [Number(major), Number(minor), Number(date)] };
  }
  const legacy = CLAUDE_LEGACY_VERSION.exec(id);
  if (legacy?.[3] !== undefined) {
    const [, major, minor = '0', family, date = '0', variant = ''] = legacy;
    return { family: `${family}${variant}`, version: [Number(major), Number(minor), Number(date)] };
  }
  return null;
}

function codexVersion(id: string): ModelVersion | null {
  const match = CODEX_VERSION.exec(id);
  if (match?.[1] === undefined || match[2] === undefined) {
    return null;
  }
  const [, family, version, suffix = ''] = match;
  return { family: `${family}${suffix}`, version: version.split('.').map(Number) };
}

function compareVersions(left: readonly number[], right: readonly number[]): number {
  for (let index = 0; index < Math.max(left.length, right.length); index += 1) {
    const leftPart = left[index] ?? 0;
    const rightPart = right[index] ?? 0;
    if (leftPart !== rightPart) {
      return leftPart > rightPart ? 1 : -1;
    }
  }
  return 0;
}

/** Die Anbieterreihenfolge bleibt innerhalb beider Gruppen erhalten. */
export function groupModelOptions(
  options: readonly ModelOption[],
  provider: 'claude' | 'codex' | 'gemini',
  alwaysVisible: ReadonlySet<string>,
): ModelGroups {
  if (provider === 'gemini') {
    return { current: [...options], older: [] };
  }
  const readVersion = provider === 'claude' ? claudeVersion : codexVersion;
  const versions = options.map((option: ModelOption) => ({
    option,
    model: readVersion(option.id),
  }));
  const newestByFamily = new Map<string, readonly number[]>();
  for (const { model } of versions) {
    if (model === null) {
      continue;
    }
    const newest = newestByFamily.get(model.family);
    if (newest === undefined || compareVersions(model.version, newest) > 0) {
      newestByFamily.set(model.family, model.version);
    }
  }

  const current: ModelOption[] = [];
  const older: ModelOption[] = [];
  for (const { option, model } of versions) {
    const newest = model === null ? undefined : newestByFamily.get(model.family);
    if (
      model !== null &&
      newest !== undefined &&
      !alwaysVisible.has(option.id) &&
      compareVersions(model.version, newest) < 0
    ) {
      older.push(option);
    } else {
      current.push(option);
    }
  }
  return { current, older };
}
