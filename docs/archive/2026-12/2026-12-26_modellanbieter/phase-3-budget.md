# Phase 3 – Kosten reservieren und verbuchen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind db/consumption.rs, db/migrations.rs, providers/catalog.rs, src/features/settings/SettingsView.tsx. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Zwei parallele Aufrufe können denselben Restbetrag nicht doppelt erhalten. Unklare Abrechnungen bleiben sichtbar.

## Aufgaben

- [x] Migration 040 für cloud_limits und cloud_requests gemäß Vertrag. In db/cloud_costs.rs reserve, settle und release mit BEGIN IMMEDIATE und eindeutiger Anfrage-ID implementieren. Belege ohne Kaskadenlöschung, Index auf Startzeit und Status. Gleicher Abschluss wirkt einmal. Kein Netzaufruf in der Transaktion.
- [x] providers/budget.rs prüft beide Grenzen einschließlich offener Reservierungen. Für eine sichere Obergrenze gesamtes zulässiges Eingabefenster zum höchsten möglichen Tarif plus erzwungenes Ausgabelimit inklusive Reasoning und sämtlicher Zuschläge ansetzen. Bei unklaren Tarifen, veraltetem Preis nach fehlgeschlagenem Aktualisieren, fehlender Ausgabebegrenzung oder unbeschränkten Extras sperren. Bei Limit Katalog vor Reservierung aktualisieren. Überlauf sperrt.
- [x] Nur nachweislich ungesendete oder sicher kostenfreie Anfragen freigeben. Bei Abbruch, Neustart oder fehlendem Betrag Reservierung halten. Unbekannte Altlast ohne Obergrenze sperrt bei nachträglich aktiviertem Limit im betroffenen Zeitraum. Grenzen bei jeder Reservierung neu lesen. Mit zwei konkurrierenden Transaktionen auf einer Kopie und Datumswechsel nachvollziehen.
- [x] Unter Modellanbieter zwei optionale USD-Felder, Restbetrag, offene Beträge und Sperrgrund anzeigen. Null sperrt, leer deaktiviert. Lokale Tages- und Monatsgrenzen aus fest gespeicherter Systemzeitzone bei Einrichtung bestimmen, Sommerzeit berücksichtigen.
- [x] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. Funktionen reserve(attemptId, target, quote), markSent(attemptId), settle(attemptId, usage, cost), release(attemptId) in db/cloud_costs.rs bündeln. Pro Vorgang eigene kurze IMMEDIATE-Transaktion. Bei Datenbankfehler niemals senden. quote enthält Anbieterrevision, Modell, Preisstand, Kontextobergrenze I, erzwungenes Ausgabelimit O und maximale Tarife. Jede neue Übertragung braucht eine neue UUID. Eine vorhandene UUID darf keinen zweiten Versand freigeben.
2. Obergrenze in Nanodollar = aufrunden((I × maximaler Eingabetarif + O × maximaler Ausgabetarif) × 1000 + Zuschläge in Nanodollar). Tarife in USD je Million. Dezimalstellen als ganzzahligen Zähler und Zehnerpotenz mit geprüfter Arithmetik führen. Cache-Schreiben und Reasoning nur dann durch den Maximalpreis abdecken, wenn sie nicht zusätzlich berechnet werden. Sonst addieren oder sperren. I umfasst Systemtext und Werkzeuge. Für O die kleinere belegte Schranke aus Modellmaximum und Kontext verwenden, wenn das Protokoll sie garantiert und der Request sie setzt. Eine fehlende Kostengarantie bei aktivem Limit führt zum Abbruch vor dem Versand.
3. In reserve nach Erwerb der Schreibsperre Uhrzeit, Grenzen, aktive Revision und Summen lesen. Für beide Perioden gilt gebucht + reserviert + offen + neue Obergrenze ≤ Limit. Jede Zeile zählt genau einmal. Null sperrt ausdrücklich. Ein unbegrenzter Versuch ohne Obergrenze bleibt bis zur Abrechnung als unbekannt erkennbar. Bei Änderung der Grenzen oder Perioden zwischen reserve und markSent erneut prüfen und die eigene Reservierung aus den bisherigen Summen herausnehmen. markSent setzt sent_at einmalig direkt vor dem Netzaufruf. Kein Netzwerk unter der Schreibsperre.
4. settle ersetzt die Reservierung durch die tatsächlichen Kosten, auch wenn sie höher sind. Überschreitung sichtbar melden und weitere Anfragen mit diesem Preisstand bei aktivem Limit sperren. Ohne eindeutige Abrechnung offen behalten. Ein späterer eindeutiger Beleg darf offen einmalig abschließen. Wiederholte identische Abschlüsse ignorieren, Widersprüche anzeigen. release nur vor markSent oder mit belegter Kostenfreiheit. Beim Neustart keine pauschale Freigabe. Alte offene Buchungen verbleiben im ursprünglichen Zeitraum.
5. Rechenfälle auf isolierter Kopie nachvollziehen. I=10000, O=1000, Tarife 2 und 5, keine Zuschläge ergeben 25000000 Nanodollar. Bei 0,04 USD Rest darf von zwei gleichzeitigen Versuchen genau einer senden. Nach Abrechnung mit 0,01 bleiben 0,03. Ein doppelter Abschluss ändert nichts. Ein Monatsrest von 0,02 blockiert trotz Tagesrest von 0,03. Mitternacht am selben Monatsende wechselt beide Schlüssel, ein gewöhnlicher Tageswechsel nur den Tag.

## Report-Back

- Migration 040 legt die gemeinsame Kostenbuchung an. Migration 039 enthält bereits die Modellkataloge. Reservierung und Versandfreigabe prüfen unter der SQLite-Schreibsperre beide Grenzen, Anbieterrevision und den aktualisierten Tarif. Die Settings zeigen Tages- und Monatslimit, Restbeträge, offene Buchungen und Sperrgründe.
- Die Windows-Probe auf einer isolierten Datenbankkopie migrierte von Schema 37 auf 40. 10.000 Eingabetokens zu 2 USD und 1.000 Ausgabetokens zu 5 USD je Million ergaben 25.000.000 Nanodollar. Zwei parallele SQLite-Verbindungen erhielten bei 0,04 USD Tagesrest genau eine Versandfreigabe. Die Abrechnung von 0,01 USD ließ 0,03 USD Tagesrest. Der zweite Abschluss wurde als Wiederholung erkannt. 0,02 USD Monatsrest sperrten den nächsten Aufruf.
- Die Probe prüfte außerdem Rundung und Überlauf, Tage und Monate an lokaler Mitternacht, Sommerzeit, erneute Limitprüfung vor Versand, Sperren bei veraltetem Preis und bei 0 USD, offene DIEM-Belege nach erneutem Öffnen, spätere Abrechnung, Mehrkosten und widersprüchliche Belege sowie Belegerhalt nach Anbieterlöschung. Sie verwendete lokale Katalogdaten und simulierte den erfolgreichen Katalogabruf.
- Die Probe bestätigte die gespeicherte Windows-Systemzeitzone bei Einrichtung. Die erste Einrichtung oder Reservierung hält sie als IANA-Namen fest. Bei gebuchten USD-Beträgen bleiben alle gelieferten Dezimalstellen im Beleg. Für die Budgetrechnung wird auf Nanodollar aufgerundet. [Zeitzonenermittlung](https://docs.rs/iana-time-zone/latest/iana_time_zone/) [Zeitzonenregeln](https://docs.rs/chrono-tz/latest/chrono_tz/)
- 🟡 Die Desktop-Ansicht und ein echter Anbieterversand sind ungeprüft. Phase 4 bindet den Transport an die gebuchte Versandfreigabe und prüft, welche Anbieterangaben einen vollständigen Kostennachweis liefern.
- `pnpm bindings` erzeugte die TypeScript-Bindings. Die vollständige Prüfkette endete nach der letzten Codeänderung mit `exit 0`.
