# ADR 100 — Speicherbremse und Obergrenze laufender Stationen

**Status:** angenommen · **Datum:** 2026-12-22

## Kontext

Die Anzeige des Verwalters stürzt ab oder friert ein, wenn Windows die Speicherzusage ausgeht ([Befund](../knowledge/stoerung-speichermangel.md)). Die App misst die Zusage seit [ADR 081](081-speicheranzeige-und-waisenschutz.md), reagierte darauf aber nur mit einer kürzeren Ruhefrist. Sie startete weiter von selbst Stationen nach dem Countdown ([ADR 048](048-umsetzung.md)), Folgesessions über „Automatisch weiter“ ([ADR 040](040-automatisch-weiter.md)) und das Weiter nach dem Kontingent-Limit ([ADR 063](063-weiter-nach-kontingent.md)). Jeder dieser Starts kann Bau- und Testläufe auslösen, die mehrere Gigabyte belegen, und bei erschöpfter Zusage scheitern Prozessstarts ganz ([ADR 097](097-git-starts-unter-speichermangel.md)).

## Optionen

- **(a) Laufende Agenten bei Speichermangel pausieren oder beenden** — verworfen: das verliert laufende Arbeit; ein Agent mitten im Bau lässt sich nicht verlustfrei anhalten.
- **(b) Nur warnen wie bisher** — verworfen: die Warnleiste sieht niemand, der über Nacht eine Umsetzung laufen lässt.
- **(c) Obergrenze je Umsetzung** — verworfen: der Speicher ist einer für alle; zwei Umsetzungen mit je zwei Stationen belegen so viel wie eine mit vier.
- **(d) Automatische Starts ab einer Schwelle halten, eine Obergrenze über alle Umsetzungen** — gewählt.

## Entscheidung

Zwei Einstellungen: „Automatische Starts bei knappem Speicher“ (`auto_start_brake`: `off`, `caution` = ab 85 %, `critical` = ab 92 %; Vorgabe ab 85 %) und „Gleichzeitig laufende Stationen“ (`max_running_stations`, 0–8, Vorgabe 0 = unbegrenzt).

`memory::brake::holds(app, already_held)` liefert den Prozentwert, solange die Bremse hält; ohne Messwert hält sie nicht. Ein Start, der schon wartet, läuft erst an, wenn die Zusage zwei Punkte unter der Schwelle liegt (`RELEASE_MARGIN`); sonst pendelt er an der Grenze.

- **Station nach dem Countdown:** `implementation::brake::start_or_hold` prüft erst den Speicher, dann die Obergrenze. Gezählt werden Stationen in „startet“, „läuft“ und „wartet auf Skript“ über alle Umsetzungen; fragende und wartende belegen keinen Platz; ist die Zahl nicht lesbar, hält die Obergrenze nicht. Prüfung und Start laufen unter einer gemeinsamen Sperre, damit zwei gleichzeitig ablaufende Zeitgeber die Obergrenze nicht beide unterlaufen. Ein Halt steht wie der Countdown nur im Speicher (`Countdowns`) und zeigt die Station als „wartet auf Speicher“ bzw. „wartet auf Platz“. Je gehaltener Station prüft der Faden `implementation-hold` alle 15 s; aus einem Halt wegen Speicher startet höchstens eine Station je 30 s, damit die Messung den vorigen Start schon sieht. ▶ startet sofort, „Abbrechen“ und das Ausschalten von „Automatisch weiter“ nehmen den Halt weg.
- **Folgesession über „Automatisch weiter“:** nach dem Countdown wird der Stand `Countdown` zu `Held`, ohne die Marke zu erhöhen; der Faden fragt alle 15 s nach und prüft dieselben Abbruchgründe wie beim Countdown.
- **Weiter nach dem Kontingent-Limit:** ist die Reset-Zeit erreicht und hält die Bremse, merkt die Session `limit_resume_held` und fragt im Takt von 30 s weiter; eine eigene Nachricht ersetzt das Warten wie bisher.

Jeder Halt und jede Freigabe schreibt eine Zeile `[bremse] …` ins Diagnose-Protokoll ([ADR 098](098-diagnose-protokoll.md)).

## Konsequenzen

- Ein gehaltener Start überlebt keinen App-Neustart: wie nach einem Countdown steht die Station danach auf „bereit“.
- Starts von Hand (▶, Senden in einer Session) bremst nichts; einzelne Sessions, die der Benutzer selbst startet oder anschreibt, sind nicht betroffen.
- 🟡 Trefferquote der Schwelle 85 %: am 2026-12-22 lag die Zusage im normalen Betrieb bei 85–90 %; die Bremse kann auf diesem Rechner oft halten. Prüfweg: nach einigen Tagen die Zeilen `[bremse]` in `verwalter.log` zählen; die Einstellung lässt sich auf „Ab 92 %“ oder „Aus“ stellen.
