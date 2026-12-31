import type { ReactElement } from 'react';
import './ModelMenu.css';

interface ModelMenuRowProps {
  name: string;
  hint: string;
  isChecked: boolean;
  isDisabled?: boolean;
  isRecommended?: boolean;
  isMenuItem?: boolean;
  onPick: () => void;
}

/** Eine wählbare Zeile der Modellmenüs: Name, Erklärung darunter, Haken an der Wahl. */
export function ModelMenuRow({
  name,
  hint,
  isChecked,
  isDisabled = false,
  isRecommended = false,
  isMenuItem = true,
  onPick,
}: ModelMenuRowProps): ReactElement {
  return (
    <button
      type="button"
      role={isMenuItem ? 'menuitemradio' : undefined}
      aria-checked={isMenuItem ? isChecked : undefined}
      aria-pressed={isMenuItem ? undefined : isChecked}
      className={`model-menu__item${isChecked ? ' model-menu__item--checked' : ''}`}
      disabled={isDisabled}
      onClick={onPick}
    >
      <span className="model-menu__text">
        <span className="model-menu__name">
          {name}
          {isRecommended && <span className="model-menu__recommendation">Empfohlen</span>}
        </span>
        {hint.length > 0 && <span className="model-menu__hint">{hint}</span>}
      </span>
      {isChecked && <CheckMark />}
    </button>
  );
}

function CheckMark(): ReactElement {
  return (
    <svg width="14" height="14" viewBox="0 0 12 12" aria-hidden="true">
      <path
        d="M2.4 6.3 4.9 8.7 9.6 3.4"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
