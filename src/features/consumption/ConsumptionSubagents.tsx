import type { ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { SubagentReceipt } from '@/lib/bindings/SubagentReceipt';
import { ConsumptionShare, shareOf } from './ConsumptionShare';
import {
  COLUMN_CALLS,
  COLUMN_COST,
  COLUMN_KIND,
  COLUMN_MODEL,
  COLUMN_PEAK,
  COLUMN_SHARE,
  COLUMN_TASK,
  SUBAGENTS_NOTE,
} from './consumptionTexts';
import { formatCount, formatModelName, formatTokens, formatUsd } from './formatConsumption';

interface ConsumptionSubagentsProps {
  receipt: ConsumptionReceipt;
}

function taskText(agent: SubagentReceipt): string {
  if (agent.description.length > 0) {
    return agent.description;
  }
  return agent.agentType;
}

export function ConsumptionSubagents({ receipt }: ConsumptionSubagentsProps): ReactElement {
  return (
    <>
      <div className="consumption__table-wrap">
        <table className="consumption__table">
          <thead>
            <tr>
              <th>{COLUMN_TASK}</th>
              <th className="consumption__hide-md">{COLUMN_KIND}</th>
              <th className="consumption__hide-md">{COLUMN_MODEL}</th>
              <th className="consumption__num">{COLUMN_CALLS}</th>
              <th className="consumption__num consumption__hide-md">{COLUMN_PEAK}</th>
              <th className="consumption__num">{COLUMN_COST}</th>
              <th className="consumption__num consumption__hide-sm">{COLUMN_SHARE}</th>
            </tr>
          </thead>
          <tbody>
            {receipt.subagents.map((agent: SubagentReceipt, position: number): ReactElement => (
              <tr key={`${String(position)}-${agent.agentType}`} className="consumption__row">
                <td className="consumption__name" title={agent.description}>
                  {taskText(agent)}
                </td>
                <td className="consumption__hide-md consumption__muted">{agent.agentType}</td>
                <td className="consumption__hide-md consumption__muted">
                  {formatModelName(agent.model)}
                </td>
                <td className="consumption__num" data-label={COLUMN_CALLS}>
                  {formatCount(agent.calls)}
                </td>
                <td className="consumption__num consumption__hide-md" data-label={COLUMN_PEAK}>
                  {formatTokens(agent.peakContext)}
                </td>
                <td className="consumption__num" data-label={COLUMN_COST}>
                  {formatUsd(agent.usd)}
                </td>
                <td className="consumption__num consumption__hide-sm" data-label={COLUMN_SHARE}>
                  <ConsumptionShare share={shareOf(agent.usd, receipt.usd)} />
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="consumption__note">{SUBAGENTS_NOTE}</p>
    </>
  );
}
