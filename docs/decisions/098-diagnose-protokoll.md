# ADR 098 — Diagnose-Protokoll: der Kern schreibt mit, wenn etwas hakt

**Status:** angenommen · **Datum:** 2026-12-22

## Kontext

Die Anzeige des Verwalters stürzt ab oder friert ein, wenn Windows die Speicherzusage (Arbeitsspeicher plus Auslagerungsdatei) ausgeht ([Befund](../knowledge/stoerung-speichermangel.md)). Datenbank und Prozessorlast sind als Ursache ausgeschlossen. Der Kern schreibt bisher kein Protokoll: ein Einfrieren lässt sich danach nicht erklären — weder, wer auf die Datenbank oder eine Session gewartet hat, noch, wann der Hauptfaden oder die Anzeige stand, noch, wie voll die Zusage war. Fehlermeldungen des Kerns (`eprintln!`) gehen in einer Release-App ins Leere, weil sie kein Konsolenfenster hat.

## Optionen

- **(a) Nur das Windows-Ereignisprotokoll auswerten** — verworfen: es kennt Abstürze von Prozessen, aber keine Wartezeiten auf Sperren, keinen Stillstand des Hauptfadens und keine Fundstellen im Code.
- **(b) Protokoll in SQLite** — verworfen: bei Speichermangel und gesperrter Datenbank wäre genau die Quelle betroffen, die erklärt werden soll; jeder Eintrag nähme dieselbe Sperre.
- **(c) Logging-Paket (`tracing`, `log`)** — verworfen: neue Abhängigkeit und Fadenwerkzeuge (Hintergrund-Schreiber), die bei erschöpfter Zusage selbst scheitern können; gebraucht wird eine Datei, eine Zeile je Aufruf.
- **(d) Eigenes Modul `diagnostics` mit offener Datei** — gewählt.

## Entscheidung

`src-tauri/src/diagnostics/mod.rs` öffnet beim Start `<Datenordner>\logs\verwalter.log` zum Anhängen und hält das Handle offen; im Fehlerfall entsteht kein neuer Faden und kein neues Handle. Jede Zeile (`JJJJ-MM-TT HH:MM:SS.mmm [bereich] Text`, Ortszeit) wird sofort geschrieben, ohne Puffer. Bei 5 MiB rotiert die Datei zu `verwalter.1.log`, dann `verwalter.2.log`; mehr als drei Dateien gibt es nie. `log` und `slow_lock` geraten nie in Panik und melden keinen Fehler.

Messpunkte: `Database::with` und `Session::lock` messen Warten (und bei der Datenbank Halten) und schreiben ab 250 ms Warten oder 500 ms Halten die Fundstelle des Aufrufers (`#[track_caller]`); ein Faden `diagnostics-watchdog` schickt alle 2 s einen leeren Auftrag an den Hauptfaden und meldet, wenn er nicht binnen 1 s antwortet; `MemoryService` schreibt den Speicherstand bei der ersten Messung, bei jedem Wechsel der Stufe und sonst höchstens je Minute; die Oberfläche meldet Stillstände ab 2 s (`diagnostics_ui_stall`) und Verlaufsladen ab 1 s (`diagnostics_ui_slow`); ein Panik-Hook schreibt die Meldung samt Fundstelle und ruft danach den vorherigen Hook; Start und Ende stehen als `[start]`.

Mit `redirect_stderr` (in der Release-App) leitet `SetStdHandle` die Fehlerausgabe unter Windows nach `logs\stderr.log` um (zum Anhängen; ab 5 MiB beim Start zu `stderr.1.log`).

**Inhaltsregel:** `verwalter.log` enthält nur Zeiten, Zahlen, Zustände, Kennungen (Session-ID, Stations-ID) und Fundstellen im Code — nie Chat-Text, Prompts, Dateiinhalte, Befehlszeilen von Agenten oder Werte von Umgebungsvariablen. Der Name einer Meldung der Oberfläche (`what`) ist auf Kleinbuchstaben und Bindestrich, höchstens 40 Zeichen geprüft; sonst steht dort `unbekannt`.

## Konsequenzen

- Ein Einfrieren lässt sich nachträglich an Wartezeiten, Stillständen und dem Speicherstand ablesen; die Einstellungen zeigen den Ordner mit einem Knopf zum Explorer.
- Die Protokolldatei kostet je Zeile einen Schreibaufruf unter einer eigenen Sperre; geschrieben wird nur bei Überschreiten einer Schwelle, bei Start/Ende und je Minute.
- Die Sperre der Session ist beim Schreiben einer langsamen `[session]`-Zeile noch gehalten; die Datenbank-Zeile entsteht erst nach deren Freigabe.
- Proben und Unterbefehle (`standalone`, `codex`, `codex-hook`) rufen `init` nicht auf; dort tut `log` nichts.
- 🟡 Die Umleitung der Fehlerausgabe ist per Probe belegt, in der laufenden Release-App aber ungeprüft.
