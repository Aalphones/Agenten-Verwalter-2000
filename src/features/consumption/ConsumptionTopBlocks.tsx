import type { ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { ReceiptBlock } from '@/lib/bindings/ReceiptBlock';
import { ConsumptionHelp } from './ConsumptionHelp';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  COLUMN_BLOCK,
  COLUMN_CARRIED,
  COLUMN_COST,
  COLUMN_FROM_CALL,
  COLUMN_KIND,
  COLUMN_SHARE,
  COLUMN_TOKENS,
  HELP_CARRIED,
  TOP_COUNT,
} from './consumptionTexts';
import { formatCount, formatTokens, formatUsd } from './formatConsumption';

interface ConsumptionTopBlocksProps {
  receipt: ConsumptionReceipt;
}

export function ConsumptionTopBlocks({ receipt }: ConsumptionTopBlocksProps): ReactElement {
  const blocks: ReceiptBlock[] = receipt.top.slice(0, TOP_COUNT);
  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table">
        <thead>
          <tr>
            <th>{COLUMN_BLOCK}</th>
            <th className="consumption__hide-md">{COLUMN_KIND}</th>
            <th className="consumption__num">{COLUMN_TOKENS}</th>
            <th className="consumption__num consumption__hide-md">{COLUMN_FROM_CALL}</th>
            <th className="consumption__num">
              {COLUMN_CARRIED} <ConsumptionHelp text={HELP_CARRIED} />
            </th>
            <th className="consumption__num">{COLUMN_COST}</th>
            <th className="consumption__num consumption__hide-sm">{COLUMN_SHARE}</th>
          </tr>
        </thead>
        <tbody>
          {blocks.map((block: ReceiptBlock, position: number): ReactElement => (
            <tr key={`${String(position)}-${block.label}`} className="consumption__row">
              <td className="consumption__name" title={block.detail}>
                <span className="consumption__muted">{position + 1}</span> {block.label}
              </td>
              <td className="consumption__hide-md consumption__muted">
                {block.theme} · {block.sub}
              </td>
              <td className="consumption__num" data-label={COLUMN_TOKENS}>
                {formatTokens(block.tokens)}
              </td>
              <td className="consumption__num consumption__hide-md" data-label={COLUMN_FROM_CALL}>
                #{formatCount(block.atCall)}
              </td>
              <td className="consumption__num" data-label={COLUMN_CARRIED}>
                {formatCount(block.carried)}×
              </td>
              <td className="consumption__num" data-label={COLUMN_COST}>
                {formatUsd(block.usd)}
              </td>
              <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                <ConsumptionShare share={shareOf(block.usd, receipt.usd)} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
