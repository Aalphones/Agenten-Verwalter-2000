import type { ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { RepeatedRead } from '@/lib/bindings/RepeatedRead';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  COLUMN_COST,
  COLUMN_FILE,
  COLUMN_READ,
  COLUMN_SHARE,
  COLUMN_TOKENS_TOTAL,
  REPEATED_COUNT,
} from './consumptionTexts';
import { formatCount, formatTokens, formatUsd } from './formatConsumption';

interface ConsumptionRepeatedProps {
  receipt: ConsumptionReceipt;
}

export function ConsumptionRepeated({ receipt }: ConsumptionRepeatedProps): ReactElement {
  const reads: RepeatedRead[] = receipt.repeated.slice(0, REPEATED_COUNT);
  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table">
        <thead>
          <tr>
            <th>{COLUMN_FILE}</th>
            <th className="consumption__num">{COLUMN_READ}</th>
            <th className="consumption__num">{COLUMN_TOKENS_TOTAL}</th>
            <th className="consumption__num">{COLUMN_COST}</th>
            <th className="consumption__num consumption__hide-sm">{COLUMN_SHARE}</th>
          </tr>
        </thead>
        <tbody>
          {reads.map((read: RepeatedRead): ReactElement => (
            <tr key={read.path} className="consumption__row">
              <td className="consumption__name" title={read.path}>
                {read.name}
              </td>
              <td className="consumption__num" data-label={COLUMN_READ}>
                {formatCount(read.count)}×
              </td>
              <td className="consumption__num" data-label={COLUMN_TOKENS_TOTAL}>
                {formatTokens(read.tokens)}
              </td>
              <td className="consumption__num" data-label={COLUMN_COST}>
                {formatUsd(read.usd)}
              </td>
              <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                <ConsumptionShare share={shareOf(read.usd, receipt.usd)} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
