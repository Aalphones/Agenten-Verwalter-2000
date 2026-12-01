import type { ReactElement } from 'react';
import { SnowflakeIcon } from '@/components/SnowflakeIcon';
import './ModelMenu.css';

const WARNING_ICON_SIZE = 14;

/** `lead` steht fett, dahinter `text`. */
export interface ModelMenuWarning {
  lead: string;
  text: string;
}

interface ModelMenuCacheWarningProps {
  warning: ModelMenuWarning;
}

/** Warnt über der Fußzeile eines Modellmenüs, was ein Wechsel am Prompt-Cache kostet. */
export function ModelMenuCacheWarning({ warning }: ModelMenuCacheWarningProps): ReactElement {
  return (
    <div className="model-menu__warning" role="note">
      <span className="model-menu__warning-icon">
        <SnowflakeIcon size={WARNING_ICON_SIZE} />
      </span>
      <span>
        <strong>{warning.lead}</strong> {warning.text}
      </span>
    </div>
  );
}
