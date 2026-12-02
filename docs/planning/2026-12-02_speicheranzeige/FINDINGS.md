# Findings

Format: `- [ ] → Phase N: <Erkenntnis>` (bzw. `→ Vault`, `→ Follow-up`). Erledigte Einträge abhaken.

- [ ] → Phase 2: Die Codex-Session startet zuerst den Verwalter-Übersetzer als Kindprozess; `codex app-server` hängt darunter. Die Prozesswurzel des in `SessionState.process` gehaltenen Agenten umfasst daher den gesamten Baum; ein PID aus `codex/rpc.rs` ist im Core nicht verfügbar und für die Speicherzuordnung nicht nötig.
- [ ] → Phase 1: Der lokalisierte Zähler `\Auslagerungsdatei(_Total)\Belegung (%)` lieferte 6,84 %; englische `\Memory`-Pfade waren auf diesem Windows nicht bekannt, `Get-CimInstance` verweigerte den Zugriff. Die Prozesszahl schwankte zwischen 264 und 274. Direkter Abgleich mit `MemorySnapshot` und `memory_details`-Zeit bei 300 Prozessen sind noch nicht gemessen.
