import type { ReactElement, ReactNode } from 'react';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatPercent } from '@/features/context/formatTokens';
import { formatResetAt, limitLabel } from '@/features/usage/usageTexts';
import type { UsageLimit } from '@/lib/bindings/UsageLimit';
import type { UsageSnapshot } from '@/lib/bindings/UsageSnapshot';
import type { UsageStatus } from '@/lib/bindings/UsageStatus';
import { planLabel } from '@/lib/labels';
import { severityOf } from '@/lib/severity';
import type { Severity } from '@/lib/severity';

const FULL_PERCENT = 100;

interface UsageProviderSectionProps {
  /** „Claude“, „Codex“ oder „Gemini“. */
  name: string;
  status: UsageStatus | null;
  /** Für ein Abo, das keine Fenster meldet. */
  noLimitsText: string;
  /** Zeitpunkt, gegen den die Rücksetzzeiten gelesen werden. */
  now: number;
  /** Steht zwischen den Fenstern und einem Fehler, z. B. Treiber oder ein eigenes „Aktualisieren“. */
  children?: ReactNode;
}

/** Abschnitt eines Anbieters im Kontingent-Fenster: Abo, Fenster und der Fehler des letzten Abrufs. */
export function UsageProviderSection({
  name,
  status,
  noLimitsText,
  now,
  children,
}: UsageProviderSectionProps): ReactElement {
  const snapshot: UsageSnapshot | null = status?.snapshot ?? null;

  function renderLimits(): ReactElement | null {
    if (snapshot === null) {
      return null;
    }
    if (snapshot.limits.length === 0) {
      return <p className="usage-popover__hint">{noLimitsText}</p>;
    }
    return (
      <ul className="usage-popover__limits">
        {snapshot.limits.map((limit: UsageLimit) => renderLimit(limit, now))}
      </ul>
    );
  }

  return (
    <section className="usage-popover__provider">
      <div className="usage-popover__provider-head">
        <h3 className="usage-popover__provider-name">{name}</h3>
        {snapshot?.plan != null && (
          <span className="usage-popover__plan">Abo: {planLabel(snapshot.plan)}</span>
        )}
      </div>
      {renderLimits()}
      {children}
      {status?.error != null && (
        <p className="usage-popover__error">
          {name}-Kontingent nicht abrufbar: {status.error}
        </p>
      )}
    </section>
  );
}

function renderLimit(limit: UsageLimit, now: number): ReactElement {
  const resetAt: string | null =
    limit.resetsAt === null ? null : formatResetAt(limit.resetsAt, now);
  const severity: Severity = severityOf(limit.percent);
  return (
    <li key={limit.kind} className={`usage-popover__limit severity severity--${severity}`}>
      <div className="usage-popover__limit-head">
        <span className="usage-popover__limit-name">
          <SeverityIcon severity={severity} />
          {limitLabel(limit.kind, limit.windowMinutes)}
        </span>
        <span className="usage-popover__percent">{formatPercent(limit.percent, 0)}</span>
      </div>
      <div className="usage-popover__bar">
        <span
          className="usage-popover__fill"
          style={{ width: `${String(Math.min(limit.percent, FULL_PERCENT))}%` }}
        />
      </div>
      {resetAt !== null && <span className="usage-popover__reset">Zurückgesetzt {resetAt}</span>}
    </li>
  );
}
