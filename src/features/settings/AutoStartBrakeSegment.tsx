import type { ReactElement } from 'react';
import type { AutoStartBrake } from '@/lib/bindings/AutoStartBrake';

interface BrakeOption {
  readonly id: AutoStartBrake;
  readonly label: string;
}

/** Die Prozente entsprechen `CAUTION_PERCENT` und `CRITICAL_PERCENT` im Core (ADR 100). */
const BRAKE_OPTIONS: readonly BrakeOption[] = [
  { id: 'off', label: 'Aus' },
  { id: 'caution', label: 'Ab 85 %' },
  { id: 'critical', label: 'Ab 92 %' },
] as const;

interface AutoStartBrakeSegmentProps {
  value: AutoStartBrake;
  onChange: (brake: AutoStartBrake) => void;
}

/** Stile stehen in `SettingsView.css` unter `settings-view__segment`. */
export function AutoStartBrakeSegment({
  value,
  onChange,
}: AutoStartBrakeSegmentProps): ReactElement {
  return (
    <div
      className="settings-view__segment"
      role="group"
      aria-label="Automatische Starts bei knappem Speicher"
    >
      {BRAKE_OPTIONS.map((option: BrakeOption) => {
        const isPressed: boolean = option.id === value;
        return (
          <button
            key={option.id}
            type="button"
            className={`settings-view__segment-button${isPressed ? ' settings-view__segment-button--pressed' : ''}`}
            aria-pressed={isPressed}
            onClick={(): void => {
              onChange(option.id);
            }}
          >
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
