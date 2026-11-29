const OPAQUE = 255;

function hexOf(channels: readonly number[]): string {
  return channels.map((channel: number) => channel.toString(16).padStart(2, '0')).join('');
}

/** Rechnet Farb-Tokens zu `#rrggbb` bzw. `rgba(…)` aus. Mermaid versteht nur einfache Farbschreibweisen; ein Token
 *  kann aber `color-mix(…)`, `oklch(…)` oder einen Verweis auf ein anderes Token enthalten. Darum wendet der Browser
 *  die Farbe auf ein Hilfselement an und malt sie in einen Pixel, dessen Wert dann feststeht. Ein Token, das sich nicht
 *  ausrechnen lässt, fehlt im Ergebnis. */
export function resolveColorTokens<Key extends string>(
  tokens: Readonly<Record<Key, string>>,
): Partial<Record<Key, string>> {
  const resolved: Partial<Record<Key, string>> = {};
  const canvas: HTMLCanvasElement = document.createElement('canvas');
  canvas.width = 1;
  canvas.height = 1;
  const context: CanvasRenderingContext2D | null = canvas.getContext('2d', {
    willReadFrequently: true,
  });
  if (context === null) {
    return resolved;
  }
  const probe: HTMLSpanElement = document.createElement('span');
  probe.style.display = 'none';
  document.body.append(probe);
  for (const key of Object.keys(tokens) as Key[]) {
    probe.style.color = '';
    probe.style.color = `var(${tokens[key]})`;
    const computed: string = getComputedStyle(probe).color;
    if (computed === '') {
      continue;
    }
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = computed;
    context.fillRect(0, 0, 1, 1);
    const [red = 0, green = 0, blue = 0, alpha = 0] = context.getImageData(0, 0, 1, 1).data;
    if (alpha === OPAQUE) {
      resolved[key] = `#${hexOf([red, green, blue])}`;
    } else {
      resolved[key] =
        `rgba(${String(red)}, ${String(green)}, ${String(blue)}, ${(alpha / OPAQUE).toFixed(3)})`;
    }
  }
  probe.remove();
  return resolved;
}
