import type { ReactElement, ReactNode } from 'react';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { useModelCacheWarning } from '@/features/promptcache/useModelCacheWarning';
import { LiveModelPicker } from '@/features/sessions/LiveModelPicker';
import { choiceOf, lockedModeOf, NOTE_AFTER_START, NOTE_BEFORE_START } from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';

interface SessionModelPickerProps {
  session: SessionSummary;
  place: 'session' | 'station';
  onChange: (choice: AgentChoice) => void;
  onClose: () => void;
  placement: 'above' | 'below';
  align: 'start' | 'end';
  /** Wie bei `ModelPicker`: steht über der Überschrift. */
  leading?: ReactNode;
}

/** Das Modellmenü einer bestehenden Session: Wahl, Sperre, Fußnote und Cache-Warnung kommen aus
 *  ihrem Stand. */
export function SessionModelPicker({
  session,
  place,
  onChange,
  onClose,
  placement,
  align,
  leading,
}: SessionModelPickerProps): ReactElement {
  const lockedMode: OperatingMode | null = lockedModeOf(session);
  const warning: ModelMenuWarning | undefined = useModelCacheWarning(session);
  return (
    <LiveModelPicker
      place={place}
      value={choiceOf(session)}
      lockedMode={lockedMode}
      onChange={onChange}
      onClose={onClose}
      placement={placement}
      align={align}
      note={lockedMode === null ? NOTE_BEFORE_START : NOTE_AFTER_START}
      leading={leading}
      warning={warning}
    />
  );
}
