import type { ReactElement } from 'react';
import { HELP_LABEL } from './consumptionTexts';

interface ConsumptionHelpProps {
  text: string;
}

/** Kleines „?“ mit der Erklärung als Tooltip. */
export function ConsumptionHelp({ text }: ConsumptionHelpProps): ReactElement {
  return (
    <span
      className="consumption__help"
      title={text}
      role="img"
      aria-label={`${HELP_LABEL}: ${text}`}
    >
      ?
    </span>
  );
}
