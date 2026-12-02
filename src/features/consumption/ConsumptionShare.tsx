import type { ReactElement } from 'react';
import { formatShare } from './formatConsumption';

const BAR_FULL_AT = 0.4;
const PERCENT = 100;

interface ConsumptionShareProps {
  share: number;
  emphasized?: boolean;
}

/** Anteil als Prozent mit kleinem Balken; der Balken ist voll bei 40 %. */
export function ConsumptionShare({
  share,
  emphasized = false,
}: ConsumptionShareProps): ReactElement {
  const width: number = Math.min(PERCENT, (PERCENT * share) / BAR_FULL_AT);
  const barClass: string = emphasized
    ? 'consumption__share-bar consumption__share-bar--accent'
    : 'consumption__share-bar';
  return (
    <span className="consumption__share">
      <span className="consumption__share-value">{formatShare(share)}</span>
      <span className={barClass} aria-hidden="true">
        <span className="consumption__share-fill" style={{ width: `${String(width)}%` }} />
      </span>
    </span>
  );
}

/** Anteil einer Summe an der Gesamtsumme; 0 bei leerer Gesamtsumme. */
export function shareOf(part: number, total: number): number {
  if (total <= 0) {
    return 0;
  }
  return part / total;
}
