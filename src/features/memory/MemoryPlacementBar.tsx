import type { ReactElement } from 'react';
import { formatGigabytesFixed } from '@/features/memory/formatBytes';
import {
  NOT_MEASURABLE,
  PLACEMENT_RAM,
  PLACEMENT_RESERVED,
  PLACEMENT_RESERVED_INFO,
  PLACEMENT_SWAP,
  PLACEMENT_TITLE,
} from '@/features/memory/memoryTexts';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';

const PERCENT = 100;

interface MemoryPlacementBarProps {
  snapshot: MemorySnapshot;
}

/** „Wo es liegt“: RAM, ausgelagert und, wo Reserviertes mitzählt, nur zugesagt im Maßstab der
 *  Grenze. Ohne Messung der Auslagerung ist auch „nur zugesagt“ nicht bestimmbar; beide Zeilen
 *  sagen „nicht messbar“. */
export function MemoryPlacementBar({ snapshot }: MemoryPlacementBarProps): ReactElement {
  const ram: number = snapshot.ramUsedBytes;
  const swap: number = snapshot.swapMeasured ? snapshot.swapUsedBytes : 0;
  const reserved: number = Math.max(0, snapshot.commitBytes - ram - swap);
  const limit: number = snapshot.limitBytes;
  const width = (bytes: number): string => `${String((bytes / limit) * PERCENT)}%`;
  const swapText: string = snapshot.swapMeasured ? formatGigabytesFixed(swap) : NOT_MEASURABLE;
  const reservedText: string = snapshot.swapMeasured
    ? formatGigabytesFixed(reserved)
    : NOT_MEASURABLE;
  const barParts: string[] = [
    `${PLACEMENT_RAM} ${formatGigabytesFixed(ram)}`,
    `${PLACEMENT_SWAP} ${swapText}`,
  ];
  if (snapshot.countsReserved) {
    barParts.push(`${PLACEMENT_RESERVED} ${reservedText}`);
  }

  return (
    <section className="memory-placement" aria-label={PLACEMENT_TITLE}>
      <h3 className="memory-popover__subtitle">{PLACEMENT_TITLE}</h3>
      <div className="memory-placement__bar" role="img" aria-label={barParts.join(', ')}>
        <span
          className="memory-placement__seg memory-placement__seg--ram"
          style={{ width: width(ram) }}
        />
        {snapshot.swapMeasured && (
          <span
            className="memory-placement__seg memory-placement__seg--swap"
            style={{ width: width(swap) }}
          />
        )}
        {snapshot.swapMeasured && snapshot.countsReserved && (
          <span
            className="memory-placement__seg memory-placement__seg--reserved"
            style={{ width: width(reserved) }}
          />
        )}
      </div>
      <dl className="memory-placement__legend">
        <dt className="memory-placement__seg--ram" />
        <dd>
          {PLACEMENT_RAM}{' '}
          <span className="memory-placement__limit">{`von ${formatGigabytesFixed(snapshot.ramTotalBytes)}`}</span>
        </dd>
        <dd className="memory-placement__num">{formatGigabytesFixed(ram)}</dd>
        <dt className="memory-placement__seg--swap" />
        <dd>{PLACEMENT_SWAP}</dd>
        <dd className="memory-placement__num">{swapText}</dd>
        {snapshot.countsReserved && (
          <>
            <dt className="memory-placement__seg--reserved" />
            <dd>
              {PLACEMENT_RESERVED}{' '}
              <button
                type="button"
                className="memory-placement__info"
                title={PLACEMENT_RESERVED_INFO}
                aria-label={PLACEMENT_RESERVED_INFO}
              >
                <svg
                  width="13"
                  height="13"
                  viewBox="0 0 14 14"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.4"
                  strokeLinecap="round"
                  aria-hidden="true"
                >
                  <circle cx="7" cy="7" r="5.5" />
                  <path d="M7 6.4v3.4" />
                  <circle cx="7" cy="4.3" r="0.5" fill="currentColor" />
                </svg>
              </button>
            </dd>
            <dd className="memory-placement__num">{reservedText}</dd>
          </>
        )}
      </dl>
    </section>
  );
}
