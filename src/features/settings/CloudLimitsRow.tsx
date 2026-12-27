import { useEffect, useState } from 'react';
import type { ReactElement, SubmitEvent } from 'react';
import { SettingRow } from '@/features/settings/SettingRow';
import type { CloudLimits } from '@/lib/bindings/CloudLimits';
import type { CloudPeriod } from '@/lib/bindings/CloudPeriod';
import { budgetErrorText, getCloudLimits, setCloudLimits } from '@/lib/cloudLimits';
import './CloudLimitsRow.css';

function localUsd(value: string): string {
  return value.replace('.', ',');
}

function remainingText(period: CloudPeriod): string {
  if (period.limitUsd === null) return 'Ohne Grenze';
  return period.remainingUsd === null
    ? 'Restbetrag unklar'
    : `Noch ${localUsd(period.remainingUsd)} USD verfügbar`;
}

function CloudLimitsForm({ initial }: { initial: CloudLimits }): ReactElement {
  const [limits, setLimits] = useState(initial);
  const [day, setDay] = useState(localUsd(initial.day.limitUsd ?? ''));
  const [month, setMonth] = useState(localUsd(initial.month.limitUsd ?? ''));
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  const [error, setError] = useState<string | null>(null);

  function apply(next: CloudLimits): void {
    setLimits(next);
    setDay(localUsd(next.day.limitUsd ?? ''));
    setMonth(localUsd(next.month.limitUsd ?? ''));
  }

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    setBusy(true);
    setError(null);
    setNotice('');
    void setCloudLimits(day, month)
      .then((next): void => {
        apply(next);
        setNotice('Kostengrenzen gespeichert.');
      })
      .catch((reason: unknown): void => {
        setError(budgetErrorText(reason));
      })
      .finally((): void => {
        setBusy(false);
      });
  }

  function reload(): void {
    setBusy(true);
    setError(null);
    setNotice('');
    void getCloudLimits()
      .then((next): void => {
        setLimits(next);
        setNotice('Beträge aktualisiert.');
      })
      .catch((reason: unknown): void => {
        setError(budgetErrorText(reason));
      })
      .finally((): void => {
        setBusy(false);
      });
  }

  return (
    <form className="cloud-limits" onSubmit={submit}>
      <div className="cloud-limits__fields">
        <div>
          <label htmlFor="cloud-day-limit">Tagesgrenze in USD</label>
          <input
            id="cloud-day-limit"
            inputMode="decimal"
            value={day}
            disabled={busy}
            aria-describedby="cloud-day-balance"
            onChange={(event): void => {
              setDay(event.target.value);
            }}
          />
          <p id="cloud-day-balance">{remainingText(limits.day)}</p>
        </div>
        <div>
          <label htmlFor="cloud-month-limit">Monatsgrenze in USD</label>
          <input
            id="cloud-month-limit"
            inputMode="decimal"
            value={month}
            disabled={busy}
            aria-describedby="cloud-month-balance"
            onChange={(event): void => {
              setMonth(event.target.value);
            }}
          />
          <p id="cloud-month-balance">{remainingText(limits.month)}</p>
        </div>
      </div>
      {limits.timezone !== null && <p>Zeitzone für beide Grenzen: {limits.timezone}</p>}
      <p>
        Reserviert und offen: {localUsd(limits.openUsd)} USD in {limits.openCount}{' '}
        {limits.openCount === 1 ? 'Buchung' : 'Buchungen'}
      </p>
      {limits.unknownOpen && <p>Weitere offene Anfragen haben keinen bekannten Betrag.</p>}
      {limits.day.block !== null && <p>{budgetErrorText(limits.day.block)}</p>}
      {limits.month.block !== null && limits.month.block !== limits.day.block && (
        <p>{budgetErrorText(limits.month.block)}</p>
      )}
      {limits.priceIssue && <p>{budgetErrorText('priceIssue')}</p>}
      <div className="cloud-limits__actions">
        <button type="submit" disabled={busy}>
          Kostengrenzen speichern
        </button>
        <button type="button" disabled={busy} onClick={reload}>
          Beträge aktualisieren
        </button>
      </div>
      {error !== null && <p role="alert">{error}</p>}
      <p role="status">{notice}</p>
    </form>
  );
}

export function CloudLimitsRow(): ReactElement {
  const [limits, setLimits] = useState<CloudLimits | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loadVersion, setLoadVersion] = useState(0);

  useEffect(() => {
    let active = true;
    void getCloudLimits()
      .then((loaded): void => {
        if (active) setLimits(loaded);
      })
      .catch((reason: unknown): void => {
        if (active) setError(budgetErrorText(reason));
      });
    return (): void => {
      active = false;
    };
  }, [loadVersion]);

  return (
    <SettingRow id="cloudLimits" isStacked>
      {error !== null ? (
        <div className="cloud-limits">
          <p role="alert">{error}</p>
          <button
            type="button"
            onClick={(): void => {
              setError(null);
              setLoadVersion((version) => version + 1);
            }}
          >
            Neu laden
          </button>
        </div>
      ) : limits === null ? (
        <p role="status">Kostengrenzen werden geladen …</p>
      ) : (
        <CloudLimitsForm initial={limits} />
      )}
    </SettingRow>
  );
}
