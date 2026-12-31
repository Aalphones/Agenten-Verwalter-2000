# Phase 3 — Katalogangaben, Standardmodell, Zuletzt benutzt

Komplexität: standard

## Kontext

Die neue Modellsuche (Phase 4) braucht Angaben, die der Katalog heute verwirft, ein gespeichertes Standardmodell je Anbieter und die zuletzt benutzten Modelle. Diese Phase ändert nur den Rust-Kern und die erzeugten Typen.

Lesen: `src-tauri/src/providers/{mod,catalog}.rs`, `src-tauri/src/db/{model_providers,model_catalogs,sessions,migrations}.rs`, `src-tauri/src/commands/providers.rs`, `src-tauri/src/lib.rs` (Befehle registrieren), `docs/conventions/rust.md`.

Feldnamen bei Venice (`GET /api/v1/models?type=text`, je Eintrag): `created` (oberste Ebene, Unix-Sekunden); unter `model_spec`: `name`, `description`, `privacy` (`private` oder `anonymized`), `uncensored`, `betaModel`; unter `model_spec.capabilities`: `optimizedForCode`. Bei anderen Anbietern bleiben diese Felder leer.

## Abnahmekriterien

1. `CatalogModel` trägt die Felder aus dem Kontrakt; fehlende Angaben ergeben `None` bzw. `false`; ein vor dieser Phase gespeicherter Katalog wird weiter gelesen.
2. Ein Katalog, dessen Name oder Beschreibung den API-Schlüssel enthält, wird wie bei der Modellkennung als `Schema`-Fehler abgelehnt.
3. Migration 044 ergänzt `model_providers.default_model_id`; `providers_set_default_model` setzt oder löscht sie für einen aktiven Anbieter, ohne `revision` zu erhöhen, und sendet `providers://changed`.
4. `providers_recent_models(id)` liefert bis zu drei verschiedene `cloud_model_id` dieses Anbieters aus `sessions`, sortiert nach letzter Aktivität absteigend.

## Checkliste

- [x] `catalog.rs`: Felder und Enum `ModelPrivacy` (`serde rename_all = "camelCase"`, `TS`), alle neuen Felder `#[serde(default)]`; Einlesen nur im Venice-Zweig außer `created`; AK 2.
- [x] `db/migrations/044_provider_default_model.sql` (`ALTER TABLE model_providers ADD COLUMN default_model_id TEXT;`), in `db/migrations.rs` eintragen.
- [x] `db/model_providers.rs`: Spalte in `list`/`active` lesen, neue Funktion `set_default_model`; `update` lässt die Spalte stehen.
- [x] `providers/mod.rs`: `ModelProvider.default_model_id`, `set_default_model`, `recent_models`.
- [x] `commands/providers.rs` und `lib.rs`: die zwei Befehle.
- [x] `pnpm bindings`, Frontend-Stellen anpassen, die `ModelProvider` oder `CatalogModel` selbst bauen (Typecheck zeigt sie).
- [x] `scripts/check.ps1` grün, Code-Map, Commit, `scripts/phase-done.ps1 … -Phase 3`.

## Report-Back

Umsetzung `4d58b0f5`. `CatalogModel` trägt die neuen Felder (`name`, `description`, `privacy` als `ModelPrivacy`, `uncensored`, `code`, `created`, `beta`) mit `#[serde(default)]`, sodass vor dieser Phase gespeicherte Kataloge weiter lesbar bleiben. Alle neuen Felder außer `created` werden nur im Venice-Zweig gelesen; `created` stammt von der obersten Eintragsebene (`> 0`). Enthält `name` oder `description` den API-Schlüssel, lehnt `parse_models` den Katalog wie bei `id` mit `CatalogError::Schema` ab.

Migration 044 ergänzt `model_providers.default_model_id`; `db/model_providers.rs` liest die Spalte in `list`/`active`, lässt sie in `update` unverändert und setzt oder löscht sie über `set_default_model` nur für aktive Anbieter ohne Revisionserhöhung. `providers_set_default_model` sperrt die Anbieter-Dateisperre vor dem Datenbank-Mutex, meldet bei gelöschtem oder fehlendem Anbieter `Conflict` und sendet `providers://changed`. `providers_recent_models` liefert über `db/sessions.rs::recent_cloud_models` bis zu drei verschiedene `cloud_model_id` aus `sessions`, nach `MAX(last_activity_at)` absteigend (Gleichstand nach Kennung aufsteigend).

Im Frontend waren keine Anpassungen an Aufrufstellen nötig, da bisher noch keine Stelle `ModelProvider` oder `CatalogModel` selbst baut. `docs/code-map.md` und die TypeScript-Bindings (`ModelPrivacy.ts`, `CatalogModel.ts`, `ModelProvider.ts`) sind nachgezogen.

Prüfung: `pnpm.cmd bindings` erfolgreich, `scripts/check.ps1` mit `exit 0`, alle 85 vorhandenen Rust-Tests (`cargo test --lib`) bestanden.

🟡 Migration 044, die neuen Befehle und das Einlesen der neuen Venice-Felder wurden in der laufenden App und gegen den echten Venice-Endpunkt noch nicht ausgeführt; es existieren dafür keine eigenen automatisierten Tests.
