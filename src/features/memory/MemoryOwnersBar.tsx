import type { CSSProperties, ReactElement } from 'react';
import { formatBytes, formatGigabytesFixed } from '@/features/memory/formatBytes';
import type { OwnerSegment } from '@/features/memory/memoryModel';
import { OWNERS_TITLE } from '@/features/memory/memoryTexts';

const PERCENT = 100;

interface MemoryOwnersBarProps {
  segments: readonly OwnerSegment[];
  limitBytes: number;
  commitBytes: number;
  /** Ob `commitBytes` auch Reserviertes enthält (Zusage) oder nur Belegtes. */
  countsReserved: boolean;
  /** Schlüssel des hervorgehobenen Eigentümers; `null` ohne Hervorhebung. */
  hotKey: string | null;
  onToggle: (key: string) => void;
}

/** „Wer belegt“: gestapelter Balken im Maßstab der Grenze samt Skala und Legende. Ein Klick auf
 *  Vorhaben oder Waisen hebt sie hervor (die übrigen Abschnitte auf 35 %), ein zweiter löst. */
export function MemoryOwnersBar({
  segments,
  limitBytes,
  commitBytes,
  countsReserved,
  hotKey,
  onToggle,
}: MemoryOwnersBarProps): ReactElement {
  const shareBase: string = countsReserved ? 'der Zusage' : 'des belegten Speichers';
  const agentsBytes: number = segments
    .filter((segment: OwnerSegment) => segment.isInteractive)
    .reduce((sum: number, segment: OwnerSegment) => sum + segment.bytes, 0);
  const agentsPercent: number =
    commitBytes === 0 ? 0 : Math.round((agentsBytes / commitBytes) * PERCENT);

  return (
    <section className="memory-owners" aria-label={OWNERS_TITLE}>
      <h3 className="memory-popover__subtitle">
        {OWNERS_TITLE}
        <span>{`Agenten ${formatBytes(agentsBytes)} · ${String(agentsPercent)} % ${shareBase}`}</span>
      </h3>
      <div className={`memory-owners__bar${hotKey === null ? '' : ' memory-owners__bar--dim'}`}>
        {segments.map((segment: OwnerSegment) => {
          const text = `${segment.label}: ${formatBytes(segment.bytes)}`;
          const className = `memory-owners__seg${segment.isOrphan ? ' memory-owners__seg--orphan' : ''}${hotKey === segment.key ? ' is-hot' : ''}`;
          const style = {
            '--segment-color': segment.color,
            width: `${String((segment.bytes / limitBytes) * PERCENT)}%`,
          } as CSSProperties;
          if (!segment.isInteractive) {
            return <span key={segment.key} className={className} style={style} title={text} />;
          }
          return (
            <button
              key={segment.key}
              type="button"
              className={className}
              style={style}
              title={text}
              aria-label={text}
              aria-pressed={hotKey === segment.key}
              onClick={(): void => {
                onToggle(segment.key);
              }}
            />
          );
        })}
      </div>
      <div className="memory-owners__scale">
        <span>0</span>
        <span>{`Grenze ${formatGigabytesFixed(limitBytes)}`}</span>
      </div>
      <ul className="memory-owners__legend">
        {segments.map((segment: OwnerSegment) => {
          const swatchClass = `memory-owners__swatch${segment.isOrphan ? ' memory-owners__swatch--orphan' : ''}`;
          const content: ReactElement = (
            <>
              <i className={swatchClass} />
              {segment.legendLabel} <b>{formatBytes(segment.bytes)}</b>
            </>
          );
          const style = { '--segment-color': segment.color } as CSSProperties;
          return (
            <li key={segment.key}>
              {segment.isInteractive ? (
                <button
                  type="button"
                  className={`memory-owners__legend-item${hotKey === segment.key ? ' is-hot' : ''}`}
                  style={style}
                  title={segment.label}
                  aria-pressed={hotKey === segment.key}
                  onClick={(): void => {
                    onToggle(segment.key);
                  }}
                >
                  {content}
                </button>
              ) : (
                <span className="memory-owners__legend-item" style={style} title={segment.label}>
                  {content}
                </span>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
