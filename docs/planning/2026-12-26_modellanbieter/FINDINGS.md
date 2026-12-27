# Erkenntnisse

Format `- [ ] → Phase N: <Erkenntnis>`

- [x] → Phase 2: Katalog und Verbindungsprüfung verwenden `providers::http_agent()` und behandeln 3xx als Fehler. Schlüssel nur für aktive IDs im Core lesen und den Authorization-Header als sensibel markieren. Fehler aus Client oder Anbieterantwort in feste Meldungen übersetzen.
- [ ] → Phase 3: `db::model_providers::active` schließt deaktivierte Anbieter aus. Die aktive ID in derselben Transaktion prüfen, die die Reservierung anlegt. Die Abrechnung verwendet die historische ID und bleibt nach Löschung möglich.
- [ ] → Phase 4: Cloud-Transport verwendet `providers::http_agent()`, wertet 3xx als Fehler aus und markiert Authorization als sensibel. Anbieterantworten und HTTP-Header können Schlüssel enthalten und gehören weder in Fehler für die UI noch in Protokolle.
- [ ] → Phase 3: Venice liefert im öffentlichen Katalog unter anderem `pricing.extended` mit Kontextschwelle und teils `cache_write_1h`. Der Katalog stellt für Staffelmodelle keinen festen Preis bereit. Bei mehreren Cache-Schreibpreisen bleibt der Schreibpreis unbekannt.
