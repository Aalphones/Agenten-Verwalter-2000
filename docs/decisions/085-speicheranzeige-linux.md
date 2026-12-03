# 085 — Speicheranzeige und Baum-Abschuss unter Linux

**Status:** angenommen · **Datum:** 2026-12-03

## Kontext

Unter Linux maß der Core keinen Speicher, die Kachel fehlte. `kill_process_tree` rief auch dort `taskkill` auf und bewirkte nichts; Hilfsprozesse überlebten „Agent beenden“ und abgelaufene Befehle. [ADR 081](081-speicheranzeige-und-waisenschutz.md) beschreibt die Anzeige unter Windows.

## Entscheidung

- **Grenze = RAM + Swap, belegt = (`MemTotal` − `MemAvailable`) + (`SwapTotal` − `SwapFree`)**, Schwellen 85 % und 92 % wie unter Windows.
- **Verbrauch je Prozess = `RssAnon` + `VmSwap`** aus `/proc/<pid>/status`.
- **Waise** = Claude- oder Codex-Kommandozeile mit der Umgebungsvariable `VERWALTER_AGENT`, deren Elternprozess PID 1 oder `systemd` ist. Linux hängt verwaiste Prozesse sofort um, deshalb greift die Windows-Regel „Elternprozess existiert nicht mehr“ nicht. Die Variable verhindert, dass ein selbst eingerichteter Claude-Dienst des Benutzers mit Beenden-Knopf erscheint.
- **Baum-Abschuss** von der Wurzel abwärts: je Prozess erst `SIGSTOP`, dann seine Kinder sammeln, zuletzt allen `SIGKILL`. PID 0, 1 und die eigene bekommen nie ein Signal.
- `kill_process_tree` (eigene Kinder) schießt unter Linux nur, wenn der Elternprozess der PID noch der Verwalter ist, denn die PID kann nach dem Ende des Kindes neu vergeben sein. „Waise beenden“ läuft über `kill_orphan_tree` ohne diese Prüfung, direkt nach der Waisen-Prüfung mit PID und Startzeit.

## Verworfen

- `Committed_AS` / `CommitLimit`: Linux sagt in der Standardeinstellung mehr zu, als da ist, und setzt die Grenze nicht durch.
- PSS aus `smaps_rollup`: genauer, aber deutlich langsamer und nur für eigene Prozesse lesbar.
- Fremdbibliothek wie `sysinfo`: `libc` genügt.
- `PR_SET_PDEATHSIG` als Gegenstück zum Job Object: das Signal kommt schon, wenn der startende Thread endet, und träfe laufende Agenten.

## Konsequenzen

- Stirbt der Verwalter unter Linux, laufen Agenten weiter; sie erscheinen dann als Waisen. macOS hat keine Speicheranzeige.
- Beendet sich die Wurzel eines Baums während der Gnadenfrist selbst, sind ihre umgehängten Kinder über den Baum nicht mehr erreichbar.
- Ab 85 % gilt auch unter Linux die halbe Ruhefrist.
- Mit zram liegt die Grenze höher als der echte Platz, die Prozentzahl fällt dort zu niedrig aus.
