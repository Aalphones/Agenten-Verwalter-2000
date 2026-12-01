import type { ReactElement, ReactNode } from 'react';
import type { ModelOption } from '@/lib/labels';
import { ModelMenuCacheWarning } from '@/components/ModelMenuCacheWarning';
import type { ModelMenuWarning } from '@/components/ModelMenuCacheWarning';
import { ModelMenuRow } from '@/components/ModelMenuRow';
import { Popover } from '@/components/Popover';
import './ModelMenu.css';

const MODEL_MENU_WIDTH = 340;

interface ModelMenuProps<Id extends string> {
  options: readonly ModelOption<Id>[];
  value: Id;
  onChange: (model: Id) => void;
  onClose: () => void;
  placement: 'above' | 'below';
  note: string;
  title?: string;
  /** Steht statt der Zeilen, wenn `options` leer ist (Codex nicht erreichbar, Liste lädt noch). */
  emptyText?: string;
  /** Warnt vor den Folgen eines Wechsels (Prompt-Cache); fehlt sie, steht kein Kasten da. */
  warning?: ModelMenuWarning | undefined;
  /** Steht über der Überschrift, durch einen Trenner abgesetzt (Denkaufwand-Punkte). */
  leading?: ReactNode;
  /** Kante, an der das Menü am Auslöser hängt. Standard `'start'`. */
  align?: 'start' | 'end';
}

/** Eine Modellliste ohne Wahl der Betriebsart; die bietet `ModelPicker`. */
export function ModelMenu<Id extends string>({
  options,
  value,
  onChange,
  onClose,
  placement,
  note,
  title = 'Modell für diese Session',
  emptyText = 'Keine Modelle verfügbar.',
  warning,
  leading,
  align = 'start',
}: ModelMenuProps<Id>): ReactElement {
  return (
    <Popover
      label="Modell"
      placement={placement}
      align={align}
      width={MODEL_MENU_WIDTH}
      onClose={onClose}
    >
      {leading !== undefined && (
        <>
          {leading}
          <div className="model-menu__sep" />
        </>
      )}
      <div className="model-menu__head">{title}</div>
      {options.length === 0 && <div className="model-menu__empty">{emptyText}</div>}
      {options.map((option: ModelOption<Id>) => (
        <ModelMenuRow
          key={option.id}
          name={option.name}
          hint={option.hint}
          isChecked={option.id === value}
          onPick={(): void => {
            onChange(option.id);
          }}
        />
      ))}
      {warning !== undefined && <ModelMenuCacheWarning warning={warning} />}
      <div className="model-menu__foot">{note}</div>
    </Popover>
  );
}
