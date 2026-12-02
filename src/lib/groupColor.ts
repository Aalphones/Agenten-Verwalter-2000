const GROUP_COLOR_COUNT = 8;
const HASH_MULTIPLIER = 31;
const HASH_MODULUS = 1_000_003;

/** Farbe eines Vorhabens als CSS-Wert (`var(--color-group-N)`): Index aus einem einfachen Hash der
 *  Vorhaben-ID, daher stabil, solange das Vorhaben existiert. Zwei Vorhaben können dieselbe Farbe
 *  bekommen; der Name steht deshalb immer daneben. */
export function groupColor(projectId: string): string {
  let hash = 0;
  for (const char of projectId) {
    hash = (hash * HASH_MULTIPLIER + (char.codePointAt(0) ?? 0)) % HASH_MODULUS;
  }
  return `var(--color-group-${String((hash % GROUP_COLOR_COUNT) + 1)})`;
}
