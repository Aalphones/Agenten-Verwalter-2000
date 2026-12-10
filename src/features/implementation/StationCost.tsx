import type { ReactElement } from 'react';
import {
  callsText,
  COMPACTION_TITLE,
  compactionsText,
  CONSUMPTION_DONE,
  CONSUMPTION_NOT_STARTED,
  COST_LABEL,
  costFactor,
  costLineTitle,
  costUsd,
  EXPECTED_LABEL,
  EXPECTED_TITLE,
  expectedText,
  factorText,
  factorTitle,
  factorTone,
  meterGeometry,
  NO_COST_TEXT,
  peakContextText,
} from '@/features/implementation/consumptionText';
import type { ExpectedCost, MeterGeometry } from '@/features/implementation/consumptionText';
import type { StationConsumption } from '@/lib/bindings/StationConsumption';
import './StationCost.css';

interface StationCostProps {
  stage: string;
  /** Auswertung der Station; `null`, solange sie fehlt oder nicht geladen werden konnte. */
  consumption: StationConsumption | null;
  /** Mittlerer Preis der Stufe für eine offene Station; `null`, wenn es keinen gibt oder die Station nicht offen ist. */
  expected: ExpectedCost | null;
}

function Separator(): ReactElement {
  return (
    <span className="station-cost__sep" aria-hidden="true">
      ·
    </span>
  );
}

/** Die Verbrauchszeile der Karte: Dollar, Balken gegen den Median der Stufe, Faktor, Aufrufe, Kontext. */
export function StationCost({
  stage,
  consumption,
  expected,
}: StationCostProps): ReactElement | null {
  function renderMeter(line: StationConsumption, factor: number): ReactElement | null {
    if (line.vsStageMedianUsd === null) {
      return null;
    }
    const geometry: MeterGeometry = meterGeometry(line.usd, line.vsStageMedianUsd);
    const tone: string = factorTone(line, factor);
    return (
      <>
        <Separator />
        <span className="station-cost__meter" aria-hidden="true">
          <span
            className={`station-cost__fill station-cost__fill--${tone}`}
            style={{ width: `${geometry.fillPercent.toFixed(1)}%` }}
          />
          <span
            className="station-cost__median"
            style={{ left: `${geometry.medianPercent.toFixed(1)}%` }}
          />
        </span>
        <span
          className={`station-cost__factor station-cost__factor--${tone}`}
          title={factorTitle(line.vsStageN)}
        >
          {factorText(factor)}
        </span>
      </>
    );
  }

  function renderCompactions(line: StationConsumption): ReactElement | null {
    if (line.compactions === 0) {
      return null;
    }
    return (
      <>
        <Separator />
        <span title={COMPACTION_TITLE}>{compactionsText(line.compactions)}</span>
      </>
    );
  }

  function renderCost(line: StationConsumption): ReactElement {
    const factor: number | null = costFactor(line);
    return (
      <div className="station-cost" title={costLineTitle(line)}>
        <span className="station-cost__label">{COST_LABEL}</span>
        <b className="station-cost__usd">{costUsd(line.usd)}</b>
        {factor !== null && renderMeter(line, factor)}
        <Separator />
        <span>{callsText(line.calls)}</span>
        <Separator />
        <span>{peakContextText(line.peakContext)}</span>
        {renderCompactions(line)}
      </div>
    );
  }

  function renderExpected(cost: ExpectedCost): ReactElement {
    return (
      <div className="station-cost" title={EXPECTED_TITLE}>
        <span className="station-cost__label">{EXPECTED_LABEL}</span>
        <span>{expectedText(cost, stage)}</span>
      </div>
    );
  }

  if (consumption === null) {
    return null;
  }
  if (consumption.state === CONSUMPTION_DONE) {
    return renderCost(consumption);
  }
  if (consumption.state === CONSUMPTION_NOT_STARTED) {
    return expected === null ? null : renderExpected(expected);
  }
  return <p className="station-cost station-cost--none">{NO_COST_TEXT}</p>;
}
