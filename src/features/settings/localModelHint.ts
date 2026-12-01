import { formatThousands } from '@/features/context/formatTokens';
import type { LocalModel } from '@/lib/bindings/LocalModel';

/** Zweite Zeile eines geladenen Modells in den Menüs: was es liest und wie viel Kontext es hat. */
export function localModelHint(model: LocalModel): string {
  const kindText: string = model.kind === 'vlm' ? 'Text und Bild' : 'Nur Text';
  const contextLength: number = model.loadedContextLength ?? model.maxContextLength;
  return `${kindText} · Kontext ${formatThousands(contextLength)}`;
}
