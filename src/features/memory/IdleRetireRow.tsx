import type { ReactElement } from 'react';
import { useMemory } from '@/features/memory/useMemory';
import { SettingRow } from '@/features/settings/SettingRow';
import type { SettingId } from '@/features/settings/settingsCatalog';
import type { MemorySnapshot } from '@/lib/bindings/MemorySnapshot';
import { memorySeverityOf } from '@/lib/memory';

const DEFAULT_IDLE_MINUTES = 30;

interface IdleRetireRowProps {
  id: SettingId;
}

/** Zeile ohne Bedienelement: nennt die Frist, nach der ein ruhender Agent beendet wird. Die
 *  Messung liefert die wirksame Frist; ab Stufe Gelb ist sie halbiert, die Grundfrist daher doppelt. */
export function IdleRetireRow({ id }: IdleRetireRowProps): ReactElement {
  const memory: MemorySnapshot | null = useMemory(true);
  let baseMinutes: number = DEFAULT_IDLE_MINUTES;
  if (memory !== null) {
    const isShortened: boolean = memorySeverityOf(memory.percent) !== 'ok';
    baseMinutes = isShortened ? memory.idleMinutes * 2 : memory.idleMinutes;
  }
  const shortenedMinutes: number = Math.round(baseMinutes / 2);
  return (
    <SettingRow id={id}>
      <span className="settings-view__plain">
        {`nach ${String(baseMinutes)} Min · ab 85 % Speicher nach ${String(shortenedMinutes)} Min`}
      </span>
    </SettingRow>
  );
}
