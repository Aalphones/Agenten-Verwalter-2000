import type { ReactElement } from 'react';
import { CloudConsumption } from './CloudConsumption';
import { ReceiptIcon } from './ConsumptionIcons';
import { CLOSE_LABEL, CLOSE_TITLE, CONSUMPTION_TITLE } from './consumptionTexts';
import './ConsumptionView.css';

const EMPTY_TEXT = 'Noch keine Cloud-Anfragen in dieser Session.';

interface CloudConsumptionViewProps {
  sessionId: string;
  onClose: () => void;
}

/** Verbrauch einer Session mit Cloud-Modell, aus dem Anfragejournal statt aus dem Claude-Verlauf. */
export function CloudConsumptionView({
  sessionId,
  onClose,
}: CloudConsumptionViewProps): ReactElement {
  return (
    <div className="consumption">
      <header className="consumption__head">
        <h1 className="consumption__title">
          <ReceiptIcon size={14} />
          {CONSUMPTION_TITLE}
        </h1>
        <span className="consumption__head-gap" />
        <button type="button" className="consumption__button" title={CLOSE_TITLE} onClick={onClose}>
          {CLOSE_LABEL}
        </button>
      </header>
      <div className="cloud-consumption-view">
        <CloudConsumption scope={{ kind: 'session', sessionId }} emptyText={EMPTY_TEXT} />
      </div>
    </div>
  );
}
