# Cloud-Kosten: offene Anfragen schätzen und getrennt zeigen

| Phase | Titel | Stufe | Status |
|---|---|---|---|
| 1 | Schätzbetrag und getrennte Anzeige | standard | complete |

## Befund (29.12.2026, Datenbank-Kopie)

Die Monatsgrenze zeigte 1,854 USD Verbrauch. Abgerechnet waren 0,083 USD (44 Anfragen). 1,771 USD waren die Höchstbetrag-Reservierungen (je 0,118 USD) von 15 offenen Anfragen ohne Kostenbeleg. Venice zeigte 0,15 USD. Die teuerste abgerechnete Anfrage desselben Modells kostete 0,0086 USD.

11 der offenen Anfragen passen zu Abbrüchen nach 120 s Wartezeit auf die Antwort; diese Frist steht seit `v1.9.0` auf 600 s. 3 passen zu unterbrochenen Streams, eine hat keinen zugehörigen Fehlereintrag.

## Abnahmekriterien

1. Eine offene, versendete Anfrage zählt mit dem höchsten abgerechneten Betrag desselben Anbieters, Modells und Tarifs, höchstens mit ihrer Reservierung. Ohne solchen Beleg zählt die Reservierung.
2. Mit dem Stand aus dem Befund ergibt sich: abgerechnet 0,083 USD, offen geschätzt 0,129 USD, verfügbar rund 9,79 von 10 USD.
3. Eine neue Anfrage muss weiterhin mit ihrer vollen Obergrenze unter die Grenze passen.
4. Offene Anfragen ohne bekannte Reservierung sperren wie bisher.
5. Das Verbrauchsfenster in der Sidebar zeigt unter dem Restbetrag „abgerechnet“ und „offen geschätzt“ mit Anzahl für den laufenden Monat, mit kurzer Erklärung als Tooltip.
6. Einstellungen und Verbrauchsansicht verwenden denselben Schätzbetrag und nennen ihn „geschätzt“ statt „reserviert“.
7. Die Prüfkette ist grün.

## Checkliste

- [x] `src-tauri/src/db/cloud_costs.rs`: SQL-Ausdruck für den angerechneten Betrag, `CloudPeriod` mit `billed_usd`, `open_usd`, `open_count`.
- [x] `src-tauri/src/db/cloud_report.rs`: `held_usd` aus demselben Ausdruck.
- [x] `pnpm bindings`
- [x] Verbrauchsfenster, Einstellungen und Verbrauchsansicht.
- [x] ADR 105, Glossar.
- [x] Prüfkette, Gegenrechnung an der Datenbank-Kopie, Release `v1.9.1`.

## Von mir gesetzt

- Gleicher Tarif als Bedingung: nach einer Preisänderung zählt wieder die Reservierung, bis der erste Beleg da ist.
- Laufende Anfragen zählen ebenfalls geschätzt: die Datenbank unterscheidet sie nicht von abgebrochenen.
- Berechnung beim Lesen, ohne Migration: die vorhandenen 15 Buchungen profitieren sofort.

## Risiken

- Die Grenze ist nicht mehr garantiert: teurere oder parallele offene Anfragen als der bisherige Höchstwert können sie überschreiten.
- Ob Venice die abgebrochenen Anfragen berechnet hat, ist ungeprüft.
- Fehlerklassen (Rust, SQLite, React) geprüft: keine einschlägig.

## Summary

Offene Cloud-Anfragen werden mit dem höchsten Beleg desselben Modells und Tarifs angerechnet. Die Rechnung an der Datenbank-Kopie ergibt abgerechnet 0,082589 USD, offen 0,128593 USD, verfügbar 9,788818 USD.

## Files touched

`src-tauri/src/db/cloud_costs.rs`, `src-tauri/src/db/cloud_report.rs`, `src/features/usage/UsagePopover.tsx`, `src/features/settings/CloudLimitsRow.tsx`, `src/features/settings/settingsCatalog.ts`, `src/features/consumption/CloudConsumption.tsx`, `src/lib/bindings/`, `docs/decisions/105-offene-cloud-kosten.md`, `docs/glossary.md`

## Commits

`192386ac` (Plan), `4e02cd5d` (Umsetzung)

## Deviations from plan

Das Verbrauchsfenster rundet alle USD-Beträge auf zwei Nachkommastellen. In der Verbrauchsansicht heißt die bisherige Spalte „Geschätzt“ jetzt „Aus Tokens“, damit sie sich vom geschätzten offenen Betrag unterscheidet.

## Follow-ups

- Venice-Einzelposten gegen die Zeiten der offenen Buchungen halten.
- Offene Buchungen mit Versand nach `v1.9.0` zählen, um zu sehen, ob die Abbrüche ausbleiben.
