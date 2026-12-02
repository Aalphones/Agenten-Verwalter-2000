import type { ReactElement } from 'react';
import type { ComparisonLine } from '@/lib/bindings/ComparisonLine';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import type { ModelShare } from '@/lib/bindings/ModelShare';
import { ConsumptionHelp } from './ConsumptionHelp';
import {
  BILLING_INPUT,
  BILLING_OUTPUT,
  BILLING_PREFIX,
  BILLING_READ,
  BILLING_THINKING,
  BILLING_WRITE,
  ESTIMATED_LABEL,
  HELP_BILLING,
  HELP_COMPARISON,
  HELP_USD,
  HIGH_LABEL,
  KPI_CALLS,
  KPI_COMPACTIONS,
  KPI_MODEL,
  KPI_PEAK,
  KPI_REWRITES,
  KPI_START,
  KPI_USD,
  baseOfText,
  comparisonText,
  comparisonTitle,
  compactionAtText,
  subagentsOfText,
} from './consumptionTexts';
import {
  formatCount,
  formatMetric,
  formatModelName,
  formatShare,
  formatTokens,
  formatUsd,
} from './formatConsumption';

const COMPARISON_MIN_SESSIONS = 5;
const METRIC_USD = 'usd';
const METRIC_CALLS = 'calls';
const METRIC_START = 'start';
const METRIC_PEAK = 'peak';
const MODEL_SEPARATOR = ' · ';

interface KpiProps {
  label: string;
  value: string;
  extra?: string | undefined;
  help?: string | undefined;
  comparison?: ComparisonLine | undefined;
}

function Kpi({ label, value, extra, help, comparison }: KpiProps): ReactElement {
  const showComparison: boolean =
    comparison !== undefined && comparison.n >= COMPARISON_MIN_SESSIONS;
  return (
    <div className="consumption__kpi">
      <div className="consumption__kpi-value">{value}</div>
      <div className="consumption__kpi-label">
        {label}
        {help === undefined ? null : <ConsumptionHelp text={help} />}
      </div>
      {extra === undefined ? null : <div className="consumption__kpi-extra">{extra}</div>}
      {showComparison && comparison !== undefined ? <KpiComparison line={comparison} /> : null}
    </div>
  );
}

function KpiComparison({ line }: { line: ComparisonLine }): ReactElement {
  const className: string = line.high
    ? 'consumption__kpi-cmp consumption__kpi-cmp--high'
    : 'consumption__kpi-cmp';
  const upper: string = formatMetric(line.metric, line.p75);
  return (
    <div className={className} title={comparisonTitle(line.n, upper)}>
      {line.high ? <strong>{HIGH_LABEL} · </strong> : null}
      {comparisonText(formatMetric(line.metric, line.median), line.n)}
      <ConsumptionHelp text={HELP_COMPARISON} />
    </div>
  );
}

function modelText(models: ModelShare[]): string {
  if (models.length === 0) {
    return '–';
  }
  if (models.length === 1) {
    return formatModelName(models[0]?.model ?? '');
  }
  return models
    .map(
      (entry: ModelShare): string => `${formatModelName(entry.model)} ${formatShare(entry.share)}`,
    )
    .join(MODEL_SEPARATOR);
}

function findComparison(receipt: ConsumptionReceipt, metric: string): ComparisonLine | undefined {
  return receipt.comparison.find((line: ComparisonLine): boolean => line.metric === metric);
}

function BillingLine({ receipt }: { receipt: ConsumptionReceipt }): ReactElement {
  const { read, write, input, output } = receipt.billing;
  const total: number = read + write + input + output;
  const part = (value: number): string => {
    if (total <= 0) {
      return formatShare(0);
    }
    return formatShare(value / total);
  };
  return (
    <p className="consumption__billing">
      {BILLING_PREFIX}{' '}
      <strong>
        {BILLING_READ} {part(read)}
      </strong>
      {MODEL_SEPARATOR}
      {BILLING_WRITE} {part(write)}
      {MODEL_SEPARATOR}
      {BILLING_OUTPUT} {part(output)} ({BILLING_THINKING} {formatShare(receipt.thinkingShare)})
      {MODEL_SEPARATOR}
      {BILLING_INPUT} {part(input)} <ConsumptionHelp text={HELP_BILLING} />
    </p>
  );
}

interface ConsumptionOverviewProps {
  receipt: ConsumptionReceipt;
}

export function ConsumptionOverview({ receipt }: ConsumptionOverviewProps): ReactElement {
  const subagentUsd: number = receipt.subagents.reduce(
    (sum: number, entry): number => sum + entry.usd,
    0,
  );
  const rewriteUsd: number = receipt.rewrites.reduce(
    (sum: number, entry): number => sum + entry.usd,
    0,
  );
  const firstCompaction: number | null = receipt.compactions[0]?.preTokens ?? null;
  const usdExtra: string[] = [];
  if (receipt.subagents.length > 0) {
    usdExtra.push(subagentsOfText(receipt.subagents.length, formatUsd(subagentUsd)));
  }
  if (receipt.usdEstimated) {
    usdExtra.push(ESTIMATED_LABEL);
  }
  const compactionExtra: string | undefined =
    firstCompaction === null ? undefined : compactionAtText(formatTokens(firstCompaction));
  return (
    <>
      <div className="consumption__kpis">
        <Kpi
          label={KPI_USD}
          value={formatUsd(receipt.usd)}
          extra={usdExtra.length > 0 ? usdExtra.join(MODEL_SEPARATOR) : undefined}
          help={HELP_USD}
          comparison={findComparison(receipt, METRIC_USD)}
        />
        <Kpi
          label={KPI_CALLS}
          value={formatCount(receipt.calls)}
          comparison={findComparison(receipt, METRIC_CALLS)}
        />
        <Kpi label={KPI_MODEL} value={modelText(receipt.models)} />
        <Kpi
          label={KPI_START}
          value={formatTokens(receipt.startContext)}
          extra={baseOfText(formatTokens(receipt.baseTokens))}
          comparison={findComparison(receipt, METRIC_START)}
        />
        <Kpi
          label={KPI_PEAK}
          value={formatTokens(receipt.peakContext)}
          comparison={findComparison(receipt, METRIC_PEAK)}
        />
        <Kpi
          label={KPI_COMPACTIONS}
          value={formatCount(receipt.compactions.length)}
          extra={compactionExtra}
        />
        <Kpi label={KPI_REWRITES} value={formatUsd(rewriteUsd)} />
      </div>
      <BillingLine receipt={receipt} />
    </>
  );
}
