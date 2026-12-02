import type { ReactElement } from 'react';

const FULL_PERCENT = 100;
const DEGREES_PER_PERCENT = 1.8;
const ARC_PATH = 'M2.5 12a8.5 8.5 0 0 1 17 0';

interface GaugeIconProps {
  /** 0 bis 100; größere Werte stehen am Anschlag. */
  percent: number;
}

/** Tacho für das Kontingent: Bogen füllt sich bis zum Verbrauch, der Zeiger zeigt den Stand. Beide
 *  ändern sich nur über Stil-Eigenschaften, damit sie zum neuen Stand gleiten statt zu springen;
 *  die Farbe kommt von `--severity-color` des umgebenden Elements. */
export function GaugeIcon({ percent }: GaugeIconProps): ReactElement {
  const clamped: number = Math.max(0, Math.min(FULL_PERCENT, percent));
  // Der Zeiger liegt waagerecht nach links (0 %) und dreht sich um den Mittelpunkt des Bogens.
  const needleDegrees: number = clamped * DEGREES_PER_PERCENT;
  return (
    <svg
      className="gauge"
      width="22"
      height="15"
      viewBox="0 0 22 15"
      fill="none"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <path className="gauge__track" d={ARC_PATH} strokeWidth="3" />
      <path
        className="gauge__fill"
        d={ARC_PATH}
        strokeWidth="3"
        pathLength="100"
        style={{ strokeDasharray: `${String(clamped)} ${String(FULL_PERCENT)}` }}
      />
      <g className="gauge__needle" style={{ transform: `rotate(${needleDegrees.toFixed(1)}deg)` }}>
        <path d="M11 12H5" stroke="currentColor" strokeWidth="1.4" />
      </g>
      <circle cx="11" cy="12" r="1.4" fill="currentColor" />
    </svg>
  );
}
