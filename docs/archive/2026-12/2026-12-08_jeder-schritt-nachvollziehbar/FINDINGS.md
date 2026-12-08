# Findings

Format: `- [ ] → Phase N: <Erkenntnis>`

- [x] → Phase 2: Claude Code 2.1.334 meldete für einen kurzen PowerShell-Vordergrundaufruf (`Write-Output vorn`) kein `task_started`. In der Probe mit 12 Sekunden Wartezeit meldeten Bash und PowerShell `task_started` mit `is_backgrounded: false`. Bei beiden lag die Datei am erwarteten Pfad. Für PowerShell waren nach zwei Sekunden 12 Bytes vorhanden.
