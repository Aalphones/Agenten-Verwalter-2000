# Venice-Abbrüche: Denktext mitschicken und abgebrochene Antworten wiederholen

| Phase | Titel | Stufe | Status |
|---|---|---|---|
| 1 | Denktext, Wiederholung und Fehlercode | standard | complete |

## Befund (29.12.2026, Datenbank-Kopie)

Eine Station mit `deepseek-v4-1-flash-1214-unrestricted` brach 17-mal ab. 14 Abbrüche lagen bei 120 bis 122 s und stammen aus der eigenen Frist, die seit `v1.9.0` behoben ist. Die drei Abbrüche danach kamen nach 291,1, 291,7 und 291,4 s mit einer Fehlermeldung des Anbieters im laufenden Stream. Eine Höchstdauer dokumentiert Venice nicht.

Autark schickt den Denktext (`reasoning_content`) nicht an das Modell zurück. Beleg: Auf Antworten mit 6.711 bis 27.878 Ausgabe-Token wuchs die nächste Eingabe neunmal um weniger als die Antwort, zum Beispiel um 188 Token nach 20.084. Das Modell plant deshalb in jedem Werkzeugschritt neu, und die Antworten wurden bis zu 250 s lang. DeepSeek verlangt den Denktext bei Anfragen mit Werkzeugen zurück, das Venice-Schema nimmt das Feld in Assistant-Nachrichten an.

Unbekannte Fehlercodes erschienen als „Der Cloud-Anbieter hat den Modellaufruf abgelehnt.“, der Code ging verloren.

## Abnahmekriterien

1. Bei Cloud-Modellen enthält jede Assistant-Nachricht im Verlauf den empfangenen Denktext, auch nach einem Neustart. Der Verlauf für LM Studio bleibt unverändert.
2. Der Platzhaltertext, den Venice für verschlüsselte Denktexte liefert, geht nicht zurück.
3. Eine abgebrochene Antwort wird höchstens zweimal wiederholt, jeder Versuch mit eigener Buchung und Budgetprüfung. Esc beendet auch die Wartezeit.
4. Fehler zu Schlüssel, Guthaben, Anfrageinhalt und Inhaltsregeln werden nicht wiederholt.
5. Die Fehlermeldung nennt den Fehlercode des Anbieters oder sagt, dass keiner angegeben war.
6. Die technischen Zeilen des Cloud-Protokolls stehen dauerhaft in `logs/verwalter.log`, ohne Anbietertext, Chat-Inhalt oder Schlüssel.
7. Der Denktext zählt in der Kontextschätzung mit. Reicht das Verdichten nicht, fällt er weg, bevor der Turn scheitert.
8. Die Prüfkette ist grün.

## Checkliste

- [x] `standalone/turn.rs`, `content.rs`, `compact.rs`: Denktext im Verlauf, Zählung, Verdichten
- [x] `standalone/llm/response.rs`, `cloud.rs`: Fehlercode, Abbruch als eigener Fall, Wiederholung
- [x] `sessions/registry.rs`, `sessions/model.rs`: Cloud-Protokoll dauerhaft
- [x] ADR 106, ADR 104, Rust-Konventionen, Code-Map
- [x] Prüffälle mit nachgestellten Streams (nicht committet), Prüfkette, Release

## Von mir gesetzt

- Ein unbekannter Fehlercode gilt nach bereits empfangenem Inhalt als Abbruch, davor als Ablehnung: eine teilweise beantwortete Anfrage war gültig.
- HTTP 5xx zählt wie ein Abbruch, weil Venice dafür selbst eine Wiederholung empfiehlt.
- Wiederholt wird mit unverändertem Denkaufwand.
- Den Meldungstext des Anbieters zeigt nur das Cloud-Protokoll im Chat, weil er Teile der Anfrage zitieren kann.

## Risiken

- Ob Venice den Denktext an das Modell weiterreicht, zeigt erst der Betrieb: Die Eingabe muss dann um mindestens die Ausgabe der vorigen Antwort wachsen.
- Der Kontext füllt sich schneller.
- Drei Versuche derselben Anfrage können alle an der Grenze scheitern und dauern dann rund 15 Minuten.
- Nach einem Modellwechsel beim selben Anbieter bekommt das neue Modell den Denktext des alten.
- Fehlerklassen (Rust) geprüft: `cargo check --release` vor dem Tag.

## Summary

Autark schickt bei Cloud-Modellen den Denktext zurück, wiederholt abgebrochene Antworten höchstens zweimal und nennt den Fehlercode des Anbieters. Entscheidung: [ADR 106](../../decisions/106-denktext-und-wiederholung.md).

## Files touched

`src-tauri/src/standalone/`, `src-tauri/src/sessions/`, `docs/decisions/106-denktext-und-wiederholung.md`, `docs/decisions/104-agent-und-modellanbieter.md`, `docs/conventions/rust.md`, `docs/code-map.md`

## Commits

`bf683cbd` (Umsetzung), Release `v1.10.0`

## Deviations from plan

Keine.

## Follow-ups

- Im Betrieb prüfen, ob die Eingabe nach einer langen Antwort um mindestens deren Ausgabe wächst.
