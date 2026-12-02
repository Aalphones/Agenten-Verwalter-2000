import type { ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { OwnRunSum } from '@/lib/bindings/OwnRunSum';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  COLUMN_COST,
  COLUMN_MODEL,
  COLUMN_PURPOSE,
  COLUMN_RUNS,
  COLUMN_SHARE,
  OWN_RUNS_NO_AMOUNT,
  OWN_RUNS_NOTE,
  SUM_LABEL,
} from './consumptionTexts';
import { formatCount, formatModelName, formatUsd } from './formatConsumption';

interface ConsumptionOwnRunsProps {
  receipt: ConsumptionReceipt;
}

function amountText(run: OwnRunSum): string {
  if (run.usd === null) {
    return OWN_RUNS_NO_AMOUNT;
  }
  return formatUsd(run.usd);
}

export function ConsumptionOwnRuns({ receipt }: ConsumptionOwnRunsProps): ReactElement {
  const sumRuns: number = receipt.ownRuns.reduce(
    (sum: number, run: OwnRunSum): number => sum + run.runs,
    0,
  );
  const sumUsd: number = receipt.ownRuns.reduce(
    (sum: number, run: OwnRunSum): number => sum + (run.usd ?? 0),
    0,
  );
  return (
    <>
      <div className="consumption__table-wrap">
        <table className="consumption__table">
          <thead>
            <tr>
              <th>{COLUMN_PURPOSE}</th>
              <th className="consumption__hide-md">{COLUMN_MODEL}</th>
              <th className="consumption__num">{COLUMN_RUNS}</th>
              <th className="consumption__num">{COLUMN_COST}</th>
              <th className="consumption__num consumption__hide-sm">{COLUMN_SHARE}</th>
            </tr>
          </thead>
          <tbody>
            {receipt.ownRuns.map((run: OwnRunSum): ReactElement => (
              <tr key={`${run.purpose}-${run.model}`} className="consumption__row">
                <td className="consumption__name">{run.purpose}</td>
                <td className="consumption__hide-md consumption__muted">
                  {formatModelName(run.model)}
                </td>
                <td className="consumption__num" data-label={COLUMN_RUNS}>
                  {formatCount(run.runs)}
                </td>
                <td className="consumption__num" data-label={COLUMN_COST}>
                  {amountText(run)}
                </td>
                <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                  <ConsumptionShare share={shareOf(run.usd ?? 0, receipt.usd)} />
                </td>
              </tr>
            ))}
            <tr className="consumption__row consumption__row--theme">
              <td className="consumption__name">{SUM_LABEL}</td>
              <td className="consumption__hide-md" />
              <td className="consumption__num" data-label={COLUMN_RUNS}>
                {formatCount(sumRuns)}
              </td>
              <td className="consumption__num" data-label={COLUMN_COST}>
                {formatUsd(sumUsd)}
              </td>
              <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                <ConsumptionShare share={shareOf(sumUsd, receipt.usd)} emphasized />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <p className="consumption__note">{OWN_RUNS_NOTE}</p>
    </>
  );
}
