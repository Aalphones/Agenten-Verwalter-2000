import { useId } from 'react';
import type { ReactElement } from 'react';
import './RamStick.css';

const BOARD_WIDTH = 38;
const CHIP_COUNT = 6;
const CHIP_GAP = 1.4;
const CHIP_LEFT = 3;
const CHIP_TOP = 3;
const CHIP_HEIGHT = 10;
const CONTACT_COUNT = 11;
const FILL_WIDTH = BOARD_WIDTH - 6;
const CHIP_WIDTH = (FILL_WIDTH - CHIP_GAP * (CHIP_COUNT - 1)) / CHIP_COUNT;
const VIEW_WIDTH = BOARD_WIDTH + 2;
const VIEW_HEIGHT = 20;
/** Die Mini-Fassung hat das Seitenverhältnis 22 : 11 wie der große Riegel und steht für die
 *  Session-Zeilen. */
const MINI_WIDTH = 22;
const MINI_HEIGHT = 11;

interface RamStickProps {
  /** Zugesagter Speicher insgesamt. */
  commitBytes: number;
  /** Grenze der Zusage (RAM + Auslagerungsdateien). */
  limitBytes: number;
  /** Davon im Arbeitsspeicher. */
  ramBytes: number;
  /** Davon in den Auslagerungsdateien. */
  swapBytes: number;
  mini?: boolean;
}

/** Speicher als RAM-Riegel: sechs Chips füllen sich von links — im RAM voll, ausgelagert in 60 %,
 *  nur zugesagt schraffiert. Die Farbe kommt von `--severity-color` des umgebenden Elements. */
export function RamStick({
  commitBytes,
  limitBytes,
  ramBytes,
  swapBytes,
  mini = false,
}: RamStickProps): ReactElement {
  const instanceId: string = useId();
  const maskId = `${instanceId}-chips`;
  const hatchId = `${instanceId}-hatch`;
  const limit: number = Math.max(limitBytes, 1);
  const ramWidth: number = Math.min(ramBytes / limit, 1) * FILL_WIDTH;
  const swapWidth: number = Math.min(swapBytes / limit, 1 - ramBytes / limit) * FILL_WIDTH;
  const reservedBytes: number = Math.max(commitBytes - ramBytes - swapBytes, 0);
  const reservedWidth: number =
    Math.min(reservedBytes / limit, Math.max(1 - (ramBytes + swapBytes) / limit, 0)) * FILL_WIDTH;
  const swapLeft: number = CHIP_LEFT + ramWidth;
  const reservedLeft: number = swapLeft + Math.max(swapWidth, 0);
  const halfBoard: number = (BOARD_WIDTH - 1) / 2;

  return (
    <svg
      className="ram-stick"
      width={mini ? MINI_WIDTH : VIEW_WIDTH}
      height={mini ? MINI_HEIGHT : VIEW_HEIGHT}
      viewBox={`0 0 ${String(VIEW_WIDTH)} ${String(VIEW_HEIGHT)}`}
      aria-hidden="true"
    >
      <defs>
        <mask id={maskId}>
          {Array.from({ length: CHIP_COUNT }, (_: unknown, index: number) => (
            <rect
              key={index}
              x={(CHIP_LEFT + index * (CHIP_WIDTH + CHIP_GAP)).toFixed(2)}
              y={CHIP_TOP}
              width={CHIP_WIDTH.toFixed(2)}
              height={CHIP_HEIGHT}
              rx=".8"
              fill="#fff"
            />
          ))}
        </mask>
        <pattern
          id={hatchId}
          width="2.6"
          height="2.6"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(45)"
        >
          <rect width="2.6" height="2.6" className="ram-stick__reserved-bg" />
          <rect width="1.2" height="2.6" className="ram-stick__reserved-line" />
        </pattern>
      </defs>
      <path
        className="ram-stick__board"
        strokeWidth="1.2"
        strokeLinejoin="round"
        d={`M1.5 1.5h${String(BOARD_WIDTH - 1)}v14h-${(halfBoard - 2).toFixed(1)}v-1.8h-3v1.8h-${(halfBoard - 1).toFixed(1)}z`}
      />
      <g mask={`url(#${maskId})`}>
        <rect
          className="ram-stick__empty"
          x={CHIP_LEFT}
          y={CHIP_TOP}
          width={FILL_WIDTH}
          height={CHIP_HEIGHT}
        />
        <rect
          className="ram-stick__ram"
          x={CHIP_LEFT}
          y={CHIP_TOP}
          width={ramWidth.toFixed(2)}
          height={CHIP_HEIGHT}
        />
        <rect
          className="ram-stick__swap"
          x={swapLeft.toFixed(2)}
          y={CHIP_TOP}
          width={Math.max(swapWidth, 0).toFixed(2)}
          height={CHIP_HEIGHT}
        />
        <rect
          fill={`url(#${hatchId})`}
          x={reservedLeft.toFixed(2)}
          y={CHIP_TOP}
          width={reservedWidth.toFixed(2)}
          height={CHIP_HEIGHT}
        />
      </g>
      {Array.from({ length: CONTACT_COUNT }, (_: unknown, index: number) => (
        <path
          key={index}
          className="ram-stick__contact"
          d={`M${(4 + index * 3.9).toFixed(1)} 16.4v2`}
          strokeWidth="1.1"
        />
      ))}
    </svg>
  );
}
