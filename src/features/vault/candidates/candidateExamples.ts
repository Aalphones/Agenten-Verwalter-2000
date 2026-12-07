import type { Operation } from '@/lib/bindings/Operation';

/** Katalog-Dateien der Bibliothek, deren `html`-Blöcke lebend gezeigt werden. */
const CATALOG_PATH = /^bauteile\/[^/]+\.md$/;

export interface CandidateExample {
  /** Pfad relativ zur Bibliothek. */
  path: string;
  /** Nummer unter den `html`-Blöcken der Datei nach der Übernahme, ab 0. */
  block: number;
}

export function isCatalogPath(designPath: string): boolean {
  return CATALOG_PATH.test(designPath);
}

function withoutFrontmatter(text: string): string {
  const match = /^---\r?\n[\s\S]*?\r?\n---\r?\n?/.exec(text);
  return match === null ? text : text.slice(match[0].length);
}

/** Die `html`-Blöcke eines Textes in der Zählung des Cores: umzäunt mit mindestens drei ` oder ~,
 *  Sprache `html` als erstes Wort der Zaunzeile, Kopfdaten nicht mitgezählt. */
export function htmlBlocks(text: string): string[] {
  const blocks: string[] = [];
  let open: { letter: string; length: number; collect: boolean } | null = null;
  let current: string[] = [];
  for (const line of withoutFrontmatter(text).split(/\r?\n/)) {
    const trimmed: string = line.trimStart();
    const letter: string = trimmed.startsWith('`') ? '`' : trimmed.startsWith('~') ? '~' : '';
    let run = 0;
    while (letter !== '' && trimmed[run] === letter) {
      run += 1;
    }
    if (open === null) {
      if (letter !== '' && run >= 3) {
        const firstWord: string = trimmed.slice(run).trim().split(/\s+/)[0] ?? '';
        open = { letter, length: run, collect: firstWord === 'html' };
        current = [];
      }
    } else if (letter === open.letter && run >= open.length && trimmed.slice(run).trim() === '') {
      if (open.collect) {
        blocks.push(`${current.join('\n')}\n`);
      }
      open = null;
    } else if (open.collect) {
      current.push(line);
    }
  }
  return blocks;
}

/** Der Text einer Datei nach den Operationen, die sie betreffen, in der Reihenfolge des Vorschlags. */
export function textAfter(existing: string, operations: readonly Operation[]): string {
  let text: string = existing;
  for (const operation of operations) {
    if (operation.art === 'neu') {
      text = operation.text;
    } else if (operation.art === 'anhaengen') {
      text = `${text}${text === '' || text.endsWith('\n') ? '' : '\n'}${operation.text}`;
    } else if (operation.alt !== null) {
      text = text.replace(operation.alt, () => operation.text);
    }
  }
  return text;
}

/** Nummern der Blöcke, die nach der Übernahme dastehen und vorher nicht: die neuen und geänderten. */
export function addedBlockNumbers(before: string, after: string): number[] {
  const remaining: Map<string, number> = new Map();
  for (const block of htmlBlocks(before)) {
    remaining.set(block, (remaining.get(block) ?? 0) + 1);
  }
  const added: number[] = [];
  htmlBlocks(after).forEach((block: string, index: number) => {
    const left: number = remaining.get(block) ?? 0;
    if (left > 0) {
      remaining.set(block, left - 1);
    } else {
      added.push(index);
    }
  });
  return added;
}
