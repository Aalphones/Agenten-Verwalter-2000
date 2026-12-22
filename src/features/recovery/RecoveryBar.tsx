import type { ReactElement } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatClock } from '@/features/chat/timeMarks';
import type { RecoveryNotice } from '@/lib/bindings/RecoveryNotice';
import { useRecoveryStore } from '@/stores/recovery';
import { useSettingsStore } from '@/stores/settings';
import './RecoveryBar.css';

const ICON_SIZE = 14;
/** Ab dieser Speicherzusage nennt die Leiste den Speicher als wahrscheinliche Ursache (Stufe Gelb). */
const MEMORY_MENTION_PERCENT = 85;

interface RecoveryBarProps {
  /** Öffnet das Speicher-Fenster; „Details“ erscheint nur bei eingeschalteter Speicheranzeige. */
  onOpenDetails: () => void;
}

/** Leiste nach einem Neuaufbau der Anzeige: nennt Uhrzeit und Speicherstand des Ausfalls, bis der Benutzer sie ausblendet. */
export function RecoveryBar({ onOpenDetails }: RecoveryBarProps): ReactElement | null {
  const notice: RecoveryNotice | null = useRecoveryStore((state) => state.notice);
  const dismiss = useRecoveryStore((state) => state.dismiss);
  const isMemoryDisplayOn: boolean = useSettingsStore(
    (state) => state.settings?.memoryDisplay ?? false,
  );

  if (notice === null) {
    return null;
  }
  return (
    <div className="recovery-bar" role="status">
      <span className="recovery-bar__icon">
        <SeverityIcon severity="caution" size={ICON_SIZE} />
      </span>
      <p className="recovery-bar__text">
        <strong>Anzeige neu geladen.</strong> {describe(notice)}
      </p>
      {isMemoryDisplayOn && (
        <button type="button" className="recovery-bar__button" onClick={onOpenDetails}>
          Details
        </button>
      )}
      <button type="button" className="recovery-bar__button" onClick={dismiss}>
        Ausblenden
      </button>
    </div>
  );
}

function describe(notice: RecoveryNotice): string {
  let memory = '';
  if (notice.percent !== null && notice.percent >= MEMORY_MENTION_PERCENT) {
    memory = `, der Speicher war zu ${String(notice.percent)} % belegt`;
  }
  return `Windows hat sie um ${formatClock(notice.at)} beendet${memory}. Sessions und Agenten liefen weiter; nicht gesendeter Text in der Eingabeleiste ist verloren.`;
}
