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

- [ ] `catalog.rs`: Felder und Enum `ModelPrivacy` (`serde rename_all = "camelCase"`, `TS`), alle neuen Felder `#[serde(default)]`; Einlesen nur im Venice-Zweig außer `created`; AK 2.
- [ ] `db/migrations/044_provider_default_model.sql` (`ALTER TABLE model_providers ADD COLUMN default_model_id TEXT;`), in `db/migrations.rs` eintragen.
- [ ] `db/model_providers.rs`: Spalte in `list`/`active` lesen, neue Funktion `set_default_model`; `update` lässt die Spalte stehen.
- [ ] `providers/mod.rs`: `ModelProvider.default_model_id`, `set_default_model`, `recent_models`.
- [ ] `commands/providers.rs` und `lib.rs`: die zwei Befehle.
- [ ] `pnpm bindings`, Frontend-Stellen anpassen, die `ModelProvider` oder `CatalogModel` selbst bauen (Typecheck zeigt sie).
- [ ] `scripts/check.ps1` grün, Code-Map, Commit, `scripts/phase-done.ps1 … -Phase 3`.

## Report-Back
