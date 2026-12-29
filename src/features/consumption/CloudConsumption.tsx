import type { ReactElement } from 'react';
import type { CloudPeriod } from '@/lib/bindings/CloudPeriod';
import type { CloudReport } from '@/lib/bindings/CloudReport';
import type { CloudScope } from '@/lib/bindings/CloudScope';
import type { CloudTokens } from '@/lib/bindings/CloudTokens';
import type { CloudTotals } from '@/lib/bindings/CloudTotals';
import { formatCount } from './formatConsumption';
import { useCloudReport } from './useCloudReport';
import './CloudConsumption.css';

const HEADING = 'Cloud-Verbrauch';
const UNKNOWN = 'unbekannt';
const PARTIAL = 'Teilsumme';
const EXPLANATION =
  'Alle Werte stammen aus dem Anfragejournal, je Versuch einmal. „Abgerechnet“ ist vom Anbieter belegt. „Offen“ ist der auf die Grenzen angerechnete Schätzbetrag von Versuchen ohne USD-Abrechnung: der höchste abgerechnete Betrag desselben Modells und Tarifs, ohne Beleg die Höchstgrenze. „Aus Tokens“ ist aus Tarif und Tokens abgeleitet und belastet keine Grenze. Die Restbeträge gelten für alle Cloud-Anfragen gemeinsam. Freigegebene Versuche zählen nicht.';

const DECIMAL = new Intl.NumberFormat('de-DE', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 6,
});

/** Zielzeile der Stationstabelle; `sessionId` öffnet den Beleg der Station. */
export interface CloudStationLabel {
  stationId: string;
  label: string;
  sessionId: string | null;
}

interface CloudConsumptionProps {
  scope: CloudScope;
  stations?: readonly CloudStationLabel[];
  onOpenStation?: (sessionId: string) => void;
  /** Ohne Text bleibt der Abschnitt bei null Anfragen verborgen. */
  emptyText?: string;
}

interface UsageRow {
  key: string;
  name: ReactElement | string;
  totals: CloudTotals;
}

function amount(value: string): string {
  return DECIMAL.format(Number(value));
}

function billedText(totals: CloudTotals): string {
  if (totals.billedCount === 0 && Number(totals.billedDiem) === 0) {
    return '–';
  }
  const parts: string[] = [`${amount(totals.billedUsd)} USD`];
  if (Number(totals.billedDiem) > 0) {
    parts.push(`${amount(totals.billedDiem)} DIEM`);
  }
  return parts.join(' · ');
}

function billedNote(totals: CloudTotals): string | null {
  if (totals.billedIncomplete || totals.openCount > 0) {
    return PARTIAL;
  }
  return null;
}

function heldText(totals: CloudTotals): string {
  if (totals.openCount > 0 && totals.openCount === totals.unknownCount) {
    return UNKNOWN;
  }
  return `${amount(totals.heldUsd)} USD`;
}

function openNote(totals: CloudTotals): string {
  const attempts: string = `${formatCount(totals.openCount)} offen`;
  if (totals.unknownCount === 0) {
    return attempts;
  }
  return `${attempts}, davon ${formatCount(totals.unknownCount)} ohne bekannten Betrag`;
}

function estimateText(totals: CloudTotals): string {
  if (totals.estimatedUsd === null) {
    return totals.openCount === 0 ? '–' : UNKNOWN;
  }
  return `≈ ${amount(totals.estimatedUsd)} USD`;
}

function estimateNote(totals: CloudTotals): string {
  if (totals.estimatedCount < totals.openCount) {
    return `${formatCount(totals.estimatedCount)} von ${formatCount(totals.openCount)} offenen`;
  }
  return 'kein zusätzlicher Abzug';
}

function tokenText(value: CloudTokens, attempts: number): string {
  if (attempts > 0 && value.missing >= attempts) {
    return UNKNOWN;
  }
  if (value.missing > 0) {
    return `${formatCount(value.tokens)} (${PARTIAL})`;
  }
  return formatCount(value.tokens);
}

/** Ohne gemeldeten Cache-Anteil kann die Eingabe noch Cache-Tokens enthalten. */
function inputText(totals: CloudTotals): string {
  const text: string = tokenText(totals.input, totals.attempts);
  if (totals.cacheRead.missing > 0 && totals.input.missing < totals.attempts) {
    return `${text} (Cache-Anteil teils ${UNKNOWN})`;
  }
  return text;
}

function remainingText(period: CloudPeriod): string {
  if (period.limitUsd === null) {
    return 'ohne Grenze';
  }
  if (period.remainingUsd === null) {
    return UNKNOWN;
  }
  return `${amount(period.remainingUsd)} USD`;
}

function Figure({
  label,
  value,
  note,
}: {
  label: string;
  value: string;
  note?: string | null;
}): ReactElement {
  return (
    <div className="cloud-consumption__figure">
      <div className="cloud-consumption__value">{value}</div>
      <div className="cloud-consumption__label">{label}</div>
      {note === undefined || note === null ? null : (
        <div className="cloud-consumption__label">{note}</div>
      )}
    </div>
  );
}

function UsageTable({
  caption,
  rows,
}: {
  caption: string;
  rows: readonly UsageRow[];
}): ReactElement {
  const columns: readonly { label: string; text: (totals: CloudTotals) => string }[] = [
    { label: 'Versuche', text: (totals): string => formatCount(totals.attempts) },
    { label: 'Abgerechnet', text: billedText },
    { label: 'Offen', text: heldText },
    { label: 'Aus Tokens', text: estimateText },
    { label: 'Eingabe ohne Cache', text: inputText },
    {
      label: 'Cache gelesen',
      text: (totals): string => tokenText(totals.cacheRead, totals.attempts),
    },
    {
      label: 'Cache geschrieben',
      text: (totals): string => tokenText(totals.cacheWrite, totals.attempts),
    },
    { label: 'Ausgabe', text: (totals): string => tokenText(totals.output, totals.attempts) },
  ];
  return (
    <div className="consumption__table-wrap">
      <table className="consumption__table">
        <thead>
          <tr>
            <th scope="col">{caption}</th>
            {columns.map((column): ReactElement => (
              <th key={column.label} scope="col" className="consumption__num">
                {column.label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((row: UsageRow): ReactElement => (
            <tr key={row.key} className="consumption__row">
              <th scope="row" className="consumption__name">
                {row.name}
              </th>
              {columns.map((column): ReactElement => (
                <td key={column.label} className="consumption__num" data-label={column.label}>
                  {column.text(row.totals)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

function stationRows(
  report: CloudReport,
  stations: readonly CloudStationLabel[],
  onOpenStation: ((sessionId: string) => void) | undefined,
): UsageRow[] {
  return stations.flatMap((station: CloudStationLabel): UsageRow[] => {
    const usage = report.stations.find((entry) => entry.stationId === station.stationId);
    if (usage === undefined) {
      return [];
    }
    const sessionId: string | null = station.sessionId;
    const name: ReactElement | string =
      sessionId === null || onOpenStation === undefined ? (
        station.label
      ) : (
        <button
          type="button"
          className="cloud-consumption__link"
          title="Beleg der Station öffnen"
          onClick={(): void => {
            onOpenStation(sessionId);
          }}
        >
          {station.label}
        </button>
      );
    return [{ key: station.stationId, name, totals: usage.totals }];
  });
}

export function CloudConsumption({
  scope,
  stations,
  onOpenStation,
  emptyText,
}: CloudConsumptionProps): ReactElement | null {
  const { report, error, reload } = useCloudReport(scope);
  if (error !== null) {
    return (
      <section className="cloud-consumption" aria-label={HEADING}>
        <p role="alert">{error}</p>
        <button type="button" className="consumption__button" onClick={reload}>
          Erneut laden
        </button>
      </section>
    );
  }
  if (report === null || (report.total.attempts === 0 && emptyText === undefined)) {
    return null;
  }
  const { total, limits } = report;
  const rows: UsageRow[] =
    stations === undefined ? [] : stationRows(report, stations, onOpenStation);
  return (
    <section className="cloud-consumption" aria-label={HEADING}>
      <h3 className="cloud-consumption__heading">{HEADING}</h3>
      <details className="cloud-consumption__help">
        <summary>Was zählt hier?</summary>
        <p>{EXPLANATION}</p>
      </details>
      {total.attempts === 0 ? (
        <p className="consumption__note">{emptyText}</p>
      ) : (
        <>
          <div className="cloud-consumption__figures">
            <Figure label="Abgerechnet" value={billedText(total)} note={billedNote(total)} />
            <Figure label="Offen (geschätzt)" value={heldText(total)} note={openNote(total)} />
            <Figure label="Aus Tokens" value={estimateText(total)} note={estimateNote(total)} />
            <Figure label="Rest heute" value={remainingText(limits.day)} />
            <Figure label="Rest diesen Monat" value={remainingText(limits.month)} />
          </div>
          {total.issueCount > 0 && (
            <p className="consumption__note" role="alert">
              {formatCount(total.issueCount)} Abrechnung(en) widersprüchlich oder höher als
              reserviert.
            </p>
          )}
          <UsageTable
            caption="Anbieter und Modell"
            rows={report.models.map((model): UsageRow => ({
              key: JSON.stringify([model.providerId, model.providerName, model.modelId]),
              name: `${model.providerName} · ${model.modelId}`,
              totals: model.totals,
            }))}
          />
          {rows.length > 0 && <UsageTable caption="Station" rows={rows} />}
        </>
      )}
    </section>
  );
}
