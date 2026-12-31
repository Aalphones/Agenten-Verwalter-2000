import type { ComponentProps, ReactElement, ReactNode } from 'react';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { useModelCacheWarning } from '@/features/promptcache/useModelCacheWarning';
import { LiveModelPicker } from '@/features/sessions/LiveModelPicker';
import {
  choiceOf,
  lockedModeOf,
  NOTE_AFTER_START,
  NOTE_BEFORE_START,
  NOTE_STATION_AFTER_START,
} from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';

interface SessionModelPickerProps {
  session: SessionSummary;
  place: 'session' | 'station';
  onChange: (choice: AgentChoice, cloudEffort?: Effort) => void;
  onPreselect?: ((choice: AgentChoice, cloudEffort?: Effort) => void) | undefined;
  onClose: () => void;
  placement: 'above' | 'below';
  align: 'start' | 'end';
  /** Wie bei `ModelPicker`: steht über der Überschrift. */
  leading?: ReactNode;
  recommendation?: ComponentProps<typeof LiveModelPicker>['recommendation'];
}

/** Das Modellmenü einer bestehenden Session: Wahl, Sperre, Fußnote und Cache-Warnung kommen aus
 *  ihrem Stand. */
export function SessionModelPicker({
  session,
  place,
  onChange,
  onPreselect,
  onClose,
  placement,
  align,
  leading,
  recommendation,
}: SessionModelPickerProps): ReactElement {
  const lockedMode: OperatingMode | null = lockedModeOf(session);
  const warning: ModelMenuWarning | undefined = useModelCacheWarning(session);
  const lockedNote: string = place === 'station' ? NOTE_STATION_AFTER_START : NOTE_AFTER_START;
  return (
    <LiveModelPicker
      place={place}
      value={choiceOf(session)}
      lockedMode={lockedMode}
      onChange={onChange}
      onPreselect={onPreselect}
      effort={session.effort}
      onClose={onClose}
      placement={placement}
      align={align}
      note={lockedMode === null ? NOTE_BEFORE_START : lockedNote}
      leading={leading}
      warning={warning}
      recommendation={recommendation}
    />
  );
}
