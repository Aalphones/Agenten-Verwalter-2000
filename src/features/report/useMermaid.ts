import { useEffect, useState } from 'react';
import type mermaidModule from 'mermaid';
import { resolveColorTokens } from '@/features/report/cssColors';
import {
  repairSyntax,
  type MermaidRepair,
  type RepairedMermaid,
} from '@/features/report/mermaidRepair';
import { useColorSchemeVersion } from '@/lib/useColorSchemeVersion';

/** Nur der Typ: das Paket selbst wird erst von `loadMermaid` nachgeladen. */
type MermaidApi = typeof mermaidModule;

/** Zustand eines Schaubilds: wartet (nicht sichtbar oder lädt), gezeichnet oder nicht lesbar. `repairs` nennt, was
 *  vor dem Zeichnen ausgebessert werden musste. */
export type MermaidDrawing =
  | { kind: 'waiting' }
  | { kind: 'ready'; svg: string; repairs: readonly MermaidRepair[] }
  | { kind: 'failed'; message: string };

const MESSAGE_LINES = 2;

let loading: Promise<MermaidApi> | null = null;
let drawn = 0;

/** Mermaid lädt erst beim ersten Schaubild, das sichtbar wird. */
function loadMermaid(): Promise<MermaidApi> {
  loading ??= import('mermaid')
    .then((module) => module.default)
    .catch((reason: unknown) => {
      // Ein gescheiterter Ladeversuch darf den nächsten nicht sperren.
      loading = null;
      throw reason;
    });
  return loading;
}

/** Welche Mermaid-Farbe aus welchem semantischen Token kommt. */
const COLOR_TOKENS: Readonly<Record<string, string>> = {
  background: '--color-bg-surface',
  primaryColor: '--color-bg-sidebar',
  primaryTextColor: '--color-fg-primary',
  primaryBorderColor: '--color-border',
  secondaryColor: '--color-bg-hover',
  tertiaryColor: '--color-bg-surface',
  lineColor: '--color-fg-muted',
  textColor: '--color-fg-primary',
  mainBkg: '--color-bg-sidebar',
  nodeBorder: '--color-border',
  edgeLabelBackground: '--color-bg-surface',
  clusterBkg: '--color-bg-surface',
  actorBkg: '--color-bg-sidebar',
  actorBorder: '--color-border',
  actorTextColor: '--color-fg-primary',
  actorLineColor: '--color-border',
  signalColor: '--color-fg-muted',
  signalTextColor: '--color-fg-primary',
  labelBoxBkgColor: '--color-bg-sidebar',
  labelTextColor: '--color-fg-primary',
  noteBkgColor: '--color-bg-hover',
  noteTextColor: '--color-fg-primary',
  loopTextColor: '--color-fg-primary',
};

/** Die Farben des Diagramms aus den semantischen Tokens; gelesen bei jedem Zeichnen, damit Hell und Dunkel stimmen.
 *  Eine nicht ausrechenbare Farbe fällt weg, Mermaid nimmt dann seine eigene, statt das Schaubild zu verwerfen. */
function configure(mermaid: MermaidApi): void {
  const font: string = getComputedStyle(document.documentElement)
    .getPropertyValue('--font-sans')
    .trim();
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: 'strict',
    theme: 'base',
    fontFamily: font,
    flowchart: { curve: 'basis', htmlLabels: true },
    themeVariables: { fontFamily: font, fontSize: '13px', ...resolveColorTokens(COLOR_TOKENS) },
  });
}

/** Mermaid lässt bei einem Fehler Hilfselemente im Dokument liegen. */
function removeStrays(id: string): void {
  document.getElementById(`d${id}`)?.remove();
  document.getElementById(id)?.remove();
}

function messageOf(reason: unknown): string {
  const text: string = reason instanceof Error ? reason.message : String(reason);
  return text.split('\n').slice(0, MESSAGE_LINES).join(' ');
}

function nextId(): string {
  drawn += 1;
  return `report-mermaid-${String(drawn)}`;
}

/** Zeichnet das Original; ist es nicht lesbar, die ausgebesserte Fassung. Scheitert auch die, gilt der Fehler des
 *  Originals, weil er auf die Stelle im Text zeigt, die der Agent geschrieben hat. */
async function draw(
  mermaid: MermaidApi,
  code: string,
): Promise<{ svg: string; repairs: readonly MermaidRepair[] }> {
  const id: string = nextId();
  try {
    const result = await mermaid.render(id, code);
    return { svg: result.svg, repairs: [] };
  } catch (reason: unknown) {
    removeStrays(id);
    const repaired: RepairedMermaid = repairSyntax(code);
    if (repaired.repairs.length === 0) {
      throw reason;
    }
    const retryId: string = nextId();
    try {
      const result = await mermaid.render(retryId, repaired.code);
      return { svg: result.svg, repairs: repaired.repairs };
    } catch {
      removeStrays(retryId);
      throw reason;
    }
  }
}

/** Zeichnet `code`, sobald `isActive` wahr ist; zeichnet neu, wenn sich Text oder Farbschema ändern. Bis dahin bleibt
 *  die zuletzt gezeichnete Fassung stehen. */
export function useMermaid(code: string, isActive: boolean): MermaidDrawing {
  const [drawing, setDrawing] = useState<MermaidDrawing>({ kind: 'waiting' });
  const schemeVersion: number = useColorSchemeVersion();

  useEffect(() => {
    if (!isActive) {
      return undefined;
    }
    const controller = new AbortController();
    loadMermaid()
      .then(async (mermaid: MermaidApi) => {
        configure(mermaid);
        const result = await draw(mermaid, code);
        if (!controller.signal.aborted) {
          setDrawing({ kind: 'ready', svg: result.svg, repairs: result.repairs });
        }
      })
      .catch((reason: unknown) => {
        if (!controller.signal.aborted) {
          setDrawing({ kind: 'failed', message: messageOf(reason) });
        }
      });
    return (): void => {
      controller.abort();
    };
  }, [code, isActive, schemeVersion]);

  return drawing;
}
