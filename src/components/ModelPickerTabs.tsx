import type { KeyboardEvent, ReactElement } from 'react';
import './ModelPicker.css';

const LOCK_TITLE =
  'Betriebsart und Cloud-Anbieter sind seit dem Start fest. Für einen Wechsel eine neue Session anlegen.';
const CURRENT_TITLE = 'Aktuelle Wahl';

export interface ModelPickerTab<Id extends string> {
  id: Id;
  label: string;
  /** Erklärt den Reiter als Tooltip. */
  info?: string;
}

interface ModelPickerTabsProps<Id extends string> {
  /** Name der Leiste für Screenreader. */
  label: string;
  variant: 'tabs' | 'sub';
  tabs: readonly ModelPickerTab<Id>[];
  selected: Id;
  /** Ist die Wahl festgelegt, sind alle anderen Reiter gesperrt; sonst `null`. */
  lockedTo: Id | null;
  /** Trägt den Punkt der aktuellen Wahl. */
  current?: Id;
  onSelect: (id: Id) => void;
  /** Das Menü setzt beim Öffnen den Fokus auf den gewählten Reiter. */
  hasInitialFocus?: boolean;
}

/** Eine Reiterleiste des Modellmenüs; die Pfeiltasten links und rechts wechseln den Reiter. */
export function ModelPickerTabs<Id extends string>({
  label,
  variant,
  tabs,
  selected,
  lockedTo,
  current,
  onSelect,
  hasInitialFocus = false,
}: ModelPickerTabsProps<Id>): ReactElement {
  return (
    <div className={`model-picker__${variant}`} role="tablist" aria-label={label}>
      {tabs.map((tab: ModelPickerTab<Id>) => {
        const isSelected: boolean = tab.id === selected;
        const isLocked: boolean = lockedTo !== null && tab.id !== lockedTo;
        return (
          <button
            key={tab.id}
            type="button"
            role="tab"
            className="model-picker__tab"
            aria-selected={isSelected}
            tabIndex={isSelected ? 0 : -1}
            disabled={isLocked}
            title={isLocked ? LOCK_TITLE : tab.info}
            data-autofocus={hasInitialFocus && isSelected ? true : undefined}
            onClick={(): void => {
              onSelect(tab.id);
            }}
            onKeyDown={moveToNeighbor}
          >
            {isLocked && <LockMark />}
            {tab.label}
            {tab.id === current && <span className="model-picker__current" title={CURRENT_TITLE} />}
          </button>
        );
      })}
    </div>
  );
}

/** Fokussiert und wählt den Nachbarn; gesperrte Reiter werden übersprungen. */
function moveToNeighbor(event: KeyboardEvent<HTMLButtonElement>): void {
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') {
    return;
  }
  event.preventDefault();
  const enabled: HTMLButtonElement[] = Array.from(
    event.currentTarget.parentElement?.querySelectorAll<HTMLButtonElement>(
      '[role="tab"]:not(:disabled)',
    ) ?? [],
  );
  const step: number = event.key === 'ArrowRight' ? 1 : -1;
  const index: number = enabled.indexOf(event.currentTarget);
  const next: HTMLButtonElement | undefined =
    enabled[(index + step + enabled.length) % enabled.length];
  next?.focus();
  next?.click();
}

function LockMark(): ReactElement {
  return (
    <svg
      width="11"
      height="11"
      viewBox="0 0 12 12"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      aria-hidden="true"
    >
      <rect x="2.5" y="5.5" width="7" height="5" rx="1" />
      <path d="M4 5.5V4a2 2 0 0 1 4 0v1.5" />
    </svg>
  );
}
