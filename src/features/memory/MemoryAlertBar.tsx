import type { ReactElement } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { useMemory } from '@/features/memory/useMemory';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import { memorySeverityOf } from '@/lib/memory';
import { useMemoryStore } from '@/stores/memory';
import { useSettingsStore } from '@/stores/settings';
import './MemoryAlertBar.css';

const ICON_SIZE = 14;

interface MemoryAlertBarProps {
  /** Öffnet das Speicher-Fenster; ohne Angabe fehlt der Knopf „Details“. */
  onOpenDetails?: () => void;
}

/** Leiste unter der Kopfzeile, solange die Speicherzusage die Stufe Rot erreicht hat und die
 *  Speicheranzeige eingeschaltet ist. „Ausblenden“ gilt, bis die Stufe Rot verlassen wird. */
export function MemoryAlertBar({ onOpenDetails }: MemoryAlertBarProps): ReactElement | null {
  const isMemoryDisplayOn: boolean = useSettingsStore(
    (state) => state.settings?.memoryDisplay ?? false,
  );
  const memory: MemorySnapshot | null = useMemory(isMemoryDisplayOn);
  const isHidden: boolean = useMemoryStore((state) => state.isAlertHidden);
  const hideAlert = useMemoryStore((state) => state.hideAlert);

  if (memory === null || isHidden || memorySeverityOf(memory.percent) !== 'critical') {
    return null;
  }
  return (
    <div className="memory-alert-bar" role="status">
      <span className="memory-alert-bar__icon">
        <SeverityIcon severity="critical" size={ICON_SIZE} />
      </span>
      <p className="memory-alert-bar__text">
        <strong>{`Speicher fast voll (${String(memory.percent)} %).`}</strong> Neue Sessions und
        Git-Befehle können scheitern. Beende ruhende Sessions.
      </p>
      {onOpenDetails !== undefined && (
        <button type="button" className="memory-alert-bar__button" onClick={onOpenDetails}>
          Details
        </button>
      )}
      <button type="button" className="memory-alert-bar__button" onClick={hideAlert}>
        Ausblenden
      </button>
    </div>
  );
}
