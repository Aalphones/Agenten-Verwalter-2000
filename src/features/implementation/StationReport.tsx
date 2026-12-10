import { useState } from 'react';
import type { ReactElement, SyntheticEvent } from 'react';
import { Markdown } from '@/components/Markdown';
import {
  DETAIL_LOADING,
  REPORT_HEADING,
  REPORT_READ_LABEL,
} from '@/features/implementation/implementationTexts';
import { useStationDetail } from '@/features/implementation/useStationDetail';
import type { StationDetailState } from '@/features/implementation/useStationDetail';
import type { StationView } from '@/lib/bindings/StationView';
import './StationReport.css';

interface StationReportProps {
  implementationId: string;
  station: StationView;
}

/** Der Block „Abschluss“ einer fertigen Station: die Ergebniszeile und, wenn gespeichert, der volle
 *  Bericht zum Aufklappen. Ob es einen Bericht gibt, zeigt erst das Laden beim ersten Aufklappen; gibt es
 *  keinen, verschwindet der Aufklapper. */
export function StationReport({
  implementationId,
  station,
}: StationReportProps): ReactElement | null {
  const [isOpened, setOpened] = useState<boolean>(false);
  const detail: StationDetailState = useStationDetail(
    implementationId,
    station.id,
    String(station.completedAt ?? ''),
    isOpened,
  );
  if (station.state !== 'done') {
    return null;
  }
  const bericht: string | null = detail.detail?.bericht ?? null;
  const hasNoReport: boolean =
    detail.detail !== null && (bericht === null || bericht.trim() === '');

  function handleToggle(event: SyntheticEvent<HTMLDetailsElement>): void {
    if (event.currentTarget.open) {
      setOpened(true);
    }
  }

  function renderBody(): ReactElement {
    if (detail.error !== null) {
      return <p className="station-report__note">{detail.error}</p>;
    }
    if (bericht === null) {
      return <p className="station-report__note">{DETAIL_LOADING}</p>;
    }
    return <Markdown text={bericht} />;
  }

  return (
    <div className="station-report">
      <h3 className="station-report__heading">{REPORT_HEADING}</h3>
      {station.result !== null && <p className="station-report__result">{station.result}</p>}
      {!hasNoReport && (
        <details className="station-report__details" onToggle={handleToggle}>
          <summary className="station-report__summary">{REPORT_READ_LABEL}</summary>
          <div className="station-report__body">{renderBody()}</div>
        </details>
      )}
    </div>
  );
}
