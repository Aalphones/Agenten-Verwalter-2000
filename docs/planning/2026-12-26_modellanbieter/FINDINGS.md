# Erkenntnisse

Format `- [ ] → Phase N: <Erkenntnis>`

- [x] → Phase 2: Katalog und Verbindungsprüfung verwenden `providers::http_agent()` und behandeln 3xx als Fehler. Schlüssel nur für aktive IDs im Core lesen und den Authorization-Header als sensibel markieren. Fehler aus Client oder Anbieterantwort in feste Meldungen übersetzen.
- [x] → Phase 3: `db::model_providers::active` schließt deaktivierte Anbieter aus. Die aktive ID in derselben Transaktion prüfen, die die Reservierung anlegt. Die Abrechnung verwendet die historische ID und bleibt nach Löschung möglich.
- [x] → Phase 4: Cloud-Transport verwendet `providers::http_agent()`, wertet 3xx als Fehler aus und markiert Authorization als sensibel. Anbieterantworten und HTTP-Header können Schlüssel enthalten und gehören weder in Fehler für die UI noch in Protokolle.
- [x] → Phase 3: Venice liefert im öffentlichen Katalog unter anderem `pricing.extended` mit Kontextschwelle und teils `cache_write_1h`. Der Katalog stellt für Staffelmodelle keinen festen Preis bereit. Bei mehreren Cache-Schreibpreisen bleibt der Schreibpreis unbekannt.
- [x] → Phase 4: `ProviderService::quote` nimmt belegte Protokollgrenzen an. Den von `Quote::output_limit` gelieferten Wert im Request einschließlich Reasoning erzwingen. Je Übertragung eine neue UUID reservieren, direkt vor dem Versand einmal `mark_sent` erfolgreich verbuchen. Schlägt die Versandfreigabe fehl, den nachweislich ungesendeten Versuch freigeben. Bei fehlendem USD-Anteil bleibt der Beleg offen. Für die Abrechnung nach möglicher Anbieterlöschung die Versuchs-ID verwenden.
- [ ] → Phase 5: `local::resolve` nimmt eine interne Cloud-Referenz samt Datenbank entgegen. Die Auswahl muss sie für Session-, Stations- und Hilfsstarts übergeben. Vor dem ersten Versand muss die Session samt etwaiger Stationszuordnung gespeichert sein. Die Referenz nimmt die aktuelle Anbieterrevision auf. Eine laufende Instanz mit überholter Revision wird beim Versand gesperrt.
