import { invoke } from '@tauri-apps/api/core';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import type { ModelProviders } from '@/lib/bindings/ModelProviders';
import type { ProviderCatalog } from '@/lib/bindings/ProviderCatalog';
import type { ProviderError } from '@/lib/bindings/ProviderError';
import type { ProviderVerification } from '@/lib/bindings/ProviderVerification';

export const VENICE_URL = 'https://api.venice.ai/api/v1';

interface SaveProvider {
  id: string | null;
  expectedRevision: number | null;
  name: string;
  baseUrl: string;
  newKey: string | null;
}

/** @throws {ProviderError} */
export function listProviders(): Promise<ModelProviders> {
  return invoke<ModelProviders>('providers_list');
}

/** @throws {ProviderError} */
export function loadProviderCatalog(id: string, refresh: boolean): Promise<ProviderCatalog> {
  return invoke<ProviderCatalog>('providers_models', { id, refresh });
}

/** @throws {ProviderError} */
export function verifyProvider(id: string): Promise<ProviderVerification> {
  return invoke<ProviderVerification>('providers_verify', { id });
}

/** @throws {ProviderError} */
export function saveProvider(change: SaveProvider): Promise<void> {
  return invoke('providers_save', { ...change });
}

/** @throws {ProviderError} */
export function deleteProvider(provider: ModelProvider): Promise<void> {
  return invoke('providers_delete', { id: provider.id, expectedRevision: provider.revision });
}

/** @throws {ProviderError} */
export function setProviderDefaultModel(id: string, modelId: string | null): Promise<void> {
  return invoke('providers_set_default_model', { id, modelId });
}

/** @throws {ProviderError} */
export function loadRecentProviderModels(id: string): Promise<string[]> {
  return invoke<string[]>('providers_recent_models', { id });
}

export function providerHost(baseUrl: string): string | null {
  try {
    return new URL(baseUrl).host;
  } catch {
    return null;
  }
}

const ERROR_TEXT: Record<ProviderError, string> = {
  conflict: 'Der Anbieter wurde inzwischen geändert oder gelöscht. Öffne den Eintrag erneut.',
  duplicateName: 'Ein aktiver Anbieter hat bereits diesen Namen.',
  invalidName: 'Gib einen Namen für den Anbieter ein.',
  invalidUrl: 'Gib eine vollständige HTTPS-Adresse ohne Zugangsdaten, Abfrage oder Fragment ein.',
  keyRequired: 'Für diese Adresse ist ein neuer API-Schlüssel erforderlich.',
  invalidKey: 'Der API-Schlüssel enthält unzulässige Zeichen.',
  keyWrite: 'Windows konnte den API-Schlüssel nicht speichern.',
  keyRead: 'Windows konnte den Schlüsselstatus nicht lesen.',
  keyDelete: 'Windows konnte einen alten API-Schlüssel nicht entfernen.',
  credentialReference: 'Eine Schlüsselreferenz ist ungültig.',
  unsupported: 'Der Anmeldespeicher für API-Schlüssel ist nur unter Windows verfügbar.',
  database: 'Die Anbieter-Datenbank konnte nicht bearbeitet werden.',
  access: 'Der Zugriff auf die Anbieterverwaltung ist fehlgeschlagen.',
};

/** Unbekannte IPC-Fehler können Eingabedaten enthalten. Nur feste Texte anzeigen. */
export function providerErrorText(reason: unknown): string {
  if (typeof reason === 'string' && Object.prototype.hasOwnProperty.call(ERROR_TEXT, reason)) {
    return ERROR_TEXT[reason as ProviderError];
  }
  return ERROR_TEXT.access;
}
