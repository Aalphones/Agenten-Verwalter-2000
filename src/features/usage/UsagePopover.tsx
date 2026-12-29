import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { Popover } from '@/components/Popover';
import { SeverityIcon } from '@/components/SeverityIcon';
import { formatClock, formatPercent } from '@/features/context/formatTokens';
import { UsageProviderSection } from '@/features/usage/UsageProviderSection';
import { behaviorText } from '@/features/usage/usageTexts';
import type { CloudPeriod } from '@/lib/bindings/CloudPeriod';
import type { UsageBreakdown } from '@/lib/bindings/UsageBreakdown';
import type { UsageOverview } from '@/lib/bindings/UsageOverview';
import type { UsageProvider } from '@/lib/bindings/UsageProvider';
import type { UsageShare } from '@/lib/bindings/UsageShare';
import type { UsageSnapshot } from '@/lib/bindings/UsageSnapshot';
import type { UsageStatus } from '@/lib/bindings/UsageStatus';
import { budgetErrorText, getCloudLimits } from '@/lib/cloudLimits';
import { severityOf } from '@/lib/severity';
import { refreshUsage } from '@/lib/usage';
import { useSessionsStore } from '@/stores/sessions';
import './UsagePopover.css';

const USAGE_POPOVER_WIDTH = 380;

const NUMBER_FORMAT = new Intl.NumberFormat('de-DE');
const USD_FORMAT = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

const PERIODS = ['day', 'week'] as const;
type Period = (typeof PERIODS)[number];
const PERIOD_LABEL: Readonly<Record<Period, string>> = { day: 'Tag', week: 'Woche' };

const COMPARE_LABEL = 'Verbrauch vergleichen →';
const COMPARE_TITLE = 'Verbrauch über alle Sessions vergleichen';

const SKILL_EXPLANATION =
  'Aufwendige Skills lassen sich eingrenzen oder per Frontmatter auf ein günstigeres Modell legen.';
const CLAUDE_NO_LIMITS_TEXT =
  'Für dieses Konto meldet Claude kein Kontingent (zum Beispiel bei Anmeldung per API-Schlüssel).';
const CODEX_NO_LIMITS_TEXT = 'Für dieses Konto meldet Codex kein Kontingent.';
const GEMINI_NO_LIMITS_TEXT = 'Für dieses Konto meldet Gemini kein Kontingent.';
const CLOUD_EXPLANATION =
  'Abgerechnet ist vom Anbieter belegt. Offene Anfragen haben keinen Beleg: Sie zählen mit dem höchsten abgerechneten Betrag desselben Modells und Tarifs, ohne Beleg mit ihrer Höchstgrenze.';

interface UsagePopoverProps {
  overview: UsageOverview | null;
  onClose: () => void;
}

interface CloudQuotaResult {
  request: number;
  month: CloudPeriod | null;
  error: string | null;
}

export function UsagePopover({ overview, onClose }: UsagePopoverProps): ReactElement {
  const [period, setPeriod] = useState<Period>('day');
  const [cloudRequest, setCloudRequest] = useState(0);
  const [cloudQuota, setCloudQuota] = useState<CloudQuotaResult | null>(null);
  // Das Fenster wird bei jedem Öffnen neu eingehängt; so bleibt der Reset-Zeitpunkt beim Rendern stabil.
  const [now] = useState<number>(() => Date.now());
  const openConsumptionCompare = useSessionsStore((state) => state.openConsumptionCompare);
  const claude: UsageStatus | null = overview?.claude ?? null;
  const codex: UsageStatus | null = overview?.codex ?? null;
  const gemini: UsageStatus | null = overview?.gemini ?? null;
  const isLoading: boolean =
    cloudQuota?.request !== cloudRequest ||
    claude?.isLoading === true ||
    codex?.isLoading === true ||
    gemini?.isLoading === true;
  const fetchedAt: number | null = oldestFetch([claude, codex, gemini]);

  useEffect(() => {
    let active = true;
    void getCloudLimits()
      .then(({ month }): void => {
        if (active) {
          setCloudQuota({ request: cloudRequest, month, error: null });
        }
      })
      .catch((reason: unknown): void => {
        if (active) {
          setCloudQuota({ request: cloudRequest, month: null, error: budgetErrorText(reason) });
        }
      });
    return (): void => {
      active = false;
    };
  }, [cloudRequest]);

  function refresh(): void {
    setCloudRequest((request: number): number => request + 1);
    refreshProvider('claude');
    if (codex !== null) {
      refreshProvider('codex');
    }
    if (gemini !== null) {
      refreshProvider('gemini');
    }
  }

  function openCompare(): void {
    openConsumptionCompare();
    onClose();
  }

  function renderClaudeDrivers(): ReactElement | null {
    const snapshot: UsageSnapshot | null = claude?.snapshot ?? null;
    if (snapshot === null || (snapshot.day === null && snapshot.week === null)) {
      return null;
    }
    return (
      <details className="usage-popover__drivers">
        <summary className="usage-popover__drivers-summary">Was treibt den Verbrauch?</summary>
        <div className="usage-popover__drivers-body">
          <div className="usage-popover__drivers-head">
            <p className="usage-popover__note">
              Näherung aus den Sessions auf diesem Rechner — ohne andere Geräte und claude.ai
            </p>
            <div className="usage-popover__periods">
              {PERIODS.map((candidate: Period) => (
                <button
                  key={candidate}
                  type="button"
                  className="usage-popover__period"
                  aria-pressed={candidate === period}
                  onClick={(): void => {
                    setPeriod(candidate);
                  }}
                >
                  {PERIOD_LABEL[candidate]}
                </button>
              ))}
            </div>
          </div>
          {renderDrivers(snapshot[period])}
        </div>
      </details>
    );
  }

  return (
    <Popover
      label="Kontingent"
      placement="above"
      align="start"
      width={USAGE_POPOVER_WIDTH}
      onClose={onClose}
    >
      <div className="usage-popover">
        <h2 className="usage-popover__title">Kontingent</h2>
        <UsageProviderSection
          name="Claude"
          status={claude}
          noLimitsText={CLAUDE_NO_LIMITS_TEXT}
          now={now}
        >
          {renderClaudeDrivers()}
        </UsageProviderSection>
        {codex !== null && (
          <UsageProviderSection
            name="Codex"
            status={codex}
            noLimitsText={CODEX_NO_LIMITS_TEXT}
            now={now}
          />
        )}
        {gemini !== null && (
          <UsageProviderSection
            name="Gemini"
            status={gemini}
            noLimitsText={GEMINI_NO_LIMITS_TEXT}
            now={now}
          />
        )}
        {renderCloudQuota(cloudQuota)}
        <div className="usage-popover__foot">
          <span className="usage-popover__foot-start">
            <button
              type="button"
              className="usage-popover__compare"
              title={COMPARE_TITLE}
              onClick={openCompare}
            >
              {COMPARE_LABEL}
            </button>
            {fetchedAt !== null && <span>{`Stand ${formatClock(fetchedAt)}`}</span>}
          </span>
          <button
            type="button"
            className="usage-popover__refresh"
            disabled={isLoading}
            onClick={refresh}
          >
            {isLoading ? 'Lädt …' : 'Aktualisieren'}
          </button>
        </div>
      </div>
    </Popover>
  );
}

function usd(value: string): string {
  return USD_FORMAT.format(Number(value));
}

function renderCloudQuota(result: CloudQuotaResult | null): ReactElement | null {
  const month = result?.month;
  if (month?.limitUsd == null) {
    return result?.error == null ? null : (
      <p className="usage-popover__error" role="status">
        {result.error}
      </p>
    );
  }
  const limit = Number(month.limitUsd);
  const remaining = month.remainingUsd === null ? null : Number(month.remainingUsd);
  const percent =
    remaining === null ? null : limit === 0 ? 100 : ((limit - remaining) / limit) * 100;
  const severity = percent === null ? null : severityOf(percent);
  return (
    <section className="usage-popover__provider">
      <h3 className="usage-popover__provider-name">Cloud-Anbieter</h3>
      <div
        className={`usage-popover__limit${severity === null ? '' : ` severity severity--${severity}`}`}
      >
        <div className="usage-popover__limit-head">
          <span className="usage-popover__limit-name">
            {severity !== null && <SeverityIcon severity={severity} />}
            Monatsgrenze
          </span>
          {percent !== null && (
            <span className="usage-popover__percent">{formatPercent(percent, 1)}</span>
          )}
        </div>
        {percent !== null && (
          <div className="usage-popover__bar" aria-hidden="true">
            <span className="usage-popover__fill" style={{ width: `${String(percent)}%` }} />
          </div>
        )}
        <p className="usage-popover__note">
          {month.remainingUsd === null
            ? `Restbetrag unklar · Grenze ${usd(month.limitUsd)} USD`
            : `${usd(month.remainingUsd)} von ${usd(month.limitUsd)} USD verfügbar`}
        </p>
        <p className="usage-popover__note" title={CLOUD_EXPLANATION}>
          {`${usd(month.billedUsd)} USD abgerechnet · ${usd(month.openUsd)} USD offen geschätzt (${NUMBER_FORMAT.format(month.openCount)})`}
        </p>
        {month.block !== null && (
          <p className="usage-popover__error">{budgetErrorText(month.block)}</p>
        )}
      </div>
    </section>
  );
}

function refreshProvider(provider: UsageProvider): void {
  refreshUsage(true, provider).catch((reason: unknown) => {
    console.error('Kontingent nicht abrufbar', reason);
  });
}

/** Der ältere der gezeigten Stände: keine Zahl im Fenster ist älter. `null` ohne Stand. */
function oldestFetch(statuses: readonly (UsageStatus | null)[]): number | null {
  const times: number[] = statuses.flatMap((status: UsageStatus | null): number[] =>
    status?.snapshot == null ? [] : [status.snapshot.fetchedAt],
  );
  return times.length === 0 ? null : Math.min(...times);
}

function renderDrivers(breakdown: UsageBreakdown | null): ReactElement {
  if (breakdown === null) {
    return <p className="usage-popover__hint">Dafür liegen keine Daten vor.</p>;
  }
  const topSkill: UsageShare | undefined = breakdown.skills[0];
  return (
    <>
      {breakdown.behaviors.map((behavior: UsageShare) => {
        const text = behaviorText(behavior.key, behavior.percent);
        return (
          <div key={behavior.key} className="usage-popover__driver">
            <strong>{text.headline}</strong>
            {text.explanation !== null && (
              <span className="usage-popover__explanation">{text.explanation}</span>
            )}
          </div>
        );
      })}
      {topSkill !== undefined && (
        <>
          <div className="usage-popover__driver">
            <strong>
              {formatPercent(topSkill.percent, 0)} kam aus /{topSkill.key}
            </strong>
            <span className="usage-popover__explanation">{SKILL_EXPLANATION}</span>
          </div>
          <table className="usage-popover__skills">
            <thead>
              <tr>
                <th scope="col">Skills</th>
                <th scope="col" className="usage-popover__percent">
                  Anteil
                </th>
              </tr>
            </thead>
            <tbody>
              {breakdown.skills.map((skill: UsageShare) => (
                <tr key={skill.key}>
                  <td>/{skill.key}</td>
                  <td className="usage-popover__percent">{formatPercent(skill.percent, 0)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </>
      )}
      <p className="usage-popover__note">
        {NUMBER_FORMAT.format(breakdown.requestCount)} Anfragen ·{' '}
        {NUMBER_FORMAT.format(breakdown.sessionCount)} Sessions
      </p>
    </>
  );
}
