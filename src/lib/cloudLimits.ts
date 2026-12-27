import { invoke } from '@tauri-apps/api/core';
import type { BudgetError } from '@/lib/bindings/BudgetError';
import type { CloudLimits } from '@/lib/bindings/CloudLimits';
import type { CloudReport } from '@/lib/bindings/CloudReport';
import type { CloudScope } from '@/lib/bindings/CloudScope';

export function getCloudLimits(): Promise<CloudLimits> {
  return invoke<CloudLimits>('cloud_limits_get');
}

/** Verbrauch eines Ausschnitts aus dem Anfragejournal samt Restbeträgen. */
export function loadCloudReport(scope: CloudScope): Promise<CloudReport> {
  return invoke<CloudReport>('cloud_report', { scope });
}

export function setCloudLimits(dayUsd: string, monthUsd: string): Promise<CloudLimits> {
  return invoke<CloudLimits>('cloud_limits_set', {
    dayUsd: dayUsd.trim().replace(',', '.') || null,
    monthUsd: monthUsd.trim().replace(',', '.') || null,
  });
}

const ERROR_TEXT: Record<BudgetError, string> = {
  database: 'Cloud-Kosten konnten nicht gelesen oder gespeichert werden.',
  timezone: 'Die Systemzeitzone für die Kostengrenzen konnte nicht bestimmt werden.',
  invalidLimit: 'Gib je Feld einen USD-Betrag mit höchstens neun Nachkommastellen ein.',
  providerChanged: 'Der Anbieter wurde geändert oder gelöscht.',
  staleCatalog: 'Der Modellkatalog ist nicht aktuell.',
  offline: 'Das Modell ist beim Anbieter offline.',
  unknownCeiling: 'Die Kostenobergrenze dieses Aufrufs ist nicht bestimmbar.',
  dayLimit: 'Die Tagesgrenze ist erreicht.',
  monthLimit: 'Die Monatsgrenze ist erreicht.',
  unknownOpenCosts: 'Mindestens eine Anfrage im Zeitraum hat keine bekannte Kostenobergrenze.',
  priceIssue: 'Eine Abrechnung ist widersprüchlich oder höher als reserviert.',
  attemptState: 'Der Aufruf hat keinen passenden Buchungsstatus.',
  invalidReceipt: 'Der Abrechnungsbetrag konnte nicht sicher verbucht werden.',
};

export function budgetErrorText(reason: unknown): string {
  if (typeof reason === 'string' && Object.prototype.hasOwnProperty.call(ERROR_TEXT, reason)) {
    return ERROR_TEXT[reason as BudgetError];
  }
  return ERROR_TEXT.database;
}
