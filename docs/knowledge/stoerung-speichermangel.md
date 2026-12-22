# Störung: Anzeige stürzt ab oder friert ein, weil Windows der Speicher ausgeht

Stand der Messungen: 2026-12-22, Entwicklungsrechner (13,7 GB Arbeitsspeicher, feste Auslagerungsdatei 16 GB, Verwalter 1.0.0, WebView2 159.0.4402.72).

## Symptom

- Das Fenster wird weiß oder verschwindet.
- Das Fenster friert für Sekunden ein.
- Ein Chat lädt beim Öffnen verzögert.
- Gehäuft bei vielen laufenden Sessions und nach langer Laufzeit des Rechners.

## Check, der die Ursache trennt

Zeitabgleich zwischen den Abstürzen und der Windows-Meldung „virtueller Speicher unzureichend“:

- Speichermangel: `Get-WinEvent -FilterHashtable @{LogName='System'; Id=2004}` (Quelle `Microsoft-Windows-Resource-Exhaustion-Detector`). Jede Meldung nennt die drei größten Verbraucher.
- Abstürze: `Get-WinEvent -FilterHashtable @{LogName='Application'; Id=1000,1002}`, gefiltert auf `verwalter.exe` und `msedgewebview2.exe`; dazu die Absturzberichte der Anzeige unter `%LOCALAPPDATA%\com.aalphones.verwalter\EBWebView\Crashpad\reports`.
- Kennzeichen: `msedgewebview2.exe` endet mit dem Ausnahmecode `0xe0000008` (Speichermangel in Chromium).

Liegt ein Absturz Sekunden bis wenige Minuten neben einer Meldung 2004, ist es diese Störung. Ab Version mit Diagnose-Protokoll zusätzlich: `%USERPROFILE%\.verwalter\logs\verwalter.log`, Zeilen `[speicher]`, `[anzeige]`, `[hauptfaden]`, `[oberflaeche]`.

## Messwerte

- 30 Tage: 59 Meldungen 2004 an 13 Tagen.
- 13 protokollierte Abstürze: 2× der Kern (24.11., `0xc0000409`, Version 0.68.0), 6× `msedgewebview2.exe` (`0xe0000008`), 1× „reagiert nicht“ (07.12.), 4 Absturzberichte der Anzeige (09.12., 14.12. zweimal, 16.12.). Alle 13 liegen höchstens 5,5 Minuten neben einer Meldung 2004, 11 davon unter 30 Sekunden.
- Verbraucher laut den Meldungen: `python.exe` 74 Nennungen (bis 1,24 GB je Prozess), `MsMpEng.exe` 30 (bis 1,81 GB), `vmmemWSL` 30 (bis 4,79 GB), `java.exe` 23 (bis 2,78 GB), `rustc.exe` 12 (bis 3,42 GB), `msedge.exe` bis 5,05 GB.
- Momentaufnahme am 2026-12-22, 08:47:59–08:48:29: Zusage 85–90 % (25,3–26,9 von 29,7 GB), zeitweise 435 MB Arbeitsspeicher frei, bis zu 28.731 Seiten je Sekunde von der Platte nachgeladen.

## Ursache

Windows sagt Speicher nur bis zum Limit aus Arbeitsspeicher plus Auslagerungsdatei zu (hier 29,7 GB). Ist das Limit erreicht, scheitert jede weitere Anforderung, auch wenn die Auslagerungsdatei kaum belegt ist (Spitze der Belegung: 3 von 16 GB). Der Prozess der Anzeige beendet sich dann selbst; das Fenster bleibt weiß. Kurz vor dem Limit lagert Windows so stark aus, dass die Anzeige für Sekunden steht.

Die Agenten selbst sind nicht der Verbraucher: sieben Claude-Prozesse belegten zusammen 1760 MB Zusage. Teuer sind die Läufe, die sie starten (Testläufe, `rustc`, Gradle), zusammen mit WSL/Docker und dem Virenscanner.

## Ausgeschlossen

- **Datenbank:** 1117 MB groß, aber eine Seite des Verlaufs (200 Einträge) liest in 0–2 ms; die größte Session hat unter 1000 Einträge. Rund 93 % der Daten gehören zu archivierten Vorhaben.
- **Prozessor:** über 20 s gemittelt 1,03 von 12 Kernen belegt; die sieben Claude-Prozesse zusammen 0,08 Kerne.
- **Grafiktreiber:** kein Ereignis 4101, keine Bildfehler.

## Abhilfe

- In der App: Plan „Speichermangel abfangen“ (`docs/planning/2026-12-22_speichermangel-abfangen/`, nach Abschluss im Archiv): Diagnose-Protokoll, Anzeige lädt sich selbst neu, Speicherbremse für automatische Starts. Enthalten ab Version: wird beim Release eingetragen.
- Am Rechner: Auslagerungsdatei vergrößern oder von Windows verwalten lassen; verwaiste Prozesse beenden (Speicher-Fenster des Verwalters, ADR 081).

## Offen

Das Einfrieren ist bisher nur über die Speichermessung belegt, nicht über ein Protokoll der App. Das Diagnose-Protokoll soll das belegen oder widerlegen.
