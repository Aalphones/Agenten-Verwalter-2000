# Codex-Stationen: Werkzeug-Hinweis, Hilfsläufe unter Claude, richtige Modellanzeige

Anlass: die Retro des Vorhabens Tresor (Sessions 6–9 liefen unter Codex). Codex bekam Anweisungen, die Claude-Werkzeuge nennen (Grep, Read, Hooks), und fiel damit auf `rg`, ganze Dateien in der Shell und falsche `vault_get`-Pfade herein. Die Hilfsläufe der Retro scheiterten am Codex-Limit, und der Bericht zeigte Claude-Modelle für Codex-Sessions. Quelle des Auftrags: Vorhaben-Retro Tresor (`.retro/lauf-1796899512660`), Freigabe des Benutzers vom 2026-12-10.

## Phasen

| # | Phase | Datei | Rating | Status |
|---|---|---|---|---|
| 1 | Codex-Zusatzblock „Tools in this environment“ | [phase-1-zusatzblock.md](phase-1-zusatzblock.md) | standard | complete |
| 2 | Hilfsläufe laufen unter Claude | [phase-2-hilfslaeufe-claude.md](phase-2-hilfslaeufe-claude.md) | standard | complete |
| 3 | Retro nennt das echte Modell | [phase-3-retro-modellanzeige.md](phase-3-retro-modellanzeige.md) | standard | complete |
| 4 | Plan-Regel für Codex-Stationen (Planer-Skill) | [phase-4-plan-regel.md](phase-4-plan-regel.md) | mechanisch | complete |
| 5 | Wirksamkeits-Probe mit echter Codex-Station | [phase-5-probe.md](phase-5-probe.md) | standard | complete |

Die Phasen 1–4 sind voneinander unabhängig; Phase 5 braucht 1–3 im gebauten Verwalter.

## Kontrakt

Keine neue Schnittstelle zwischen Modulen. Geändert werden nur Funktionsinhalte: `codex::instructions::sections` (eine Zeichenkette mehr), `agents::claude::print::print_program` (anderes Programm für Codex-Sessions), die Typen des Modellnamens im Retro-Pfad (`ModelId` → `String`).

## Von mir gesetzt (bei der Freigabe kippbar)

- **Nur Codex-Sessions wechseln auf Claude.** Sessions in „Claude Code + LM Studio“ und „Autark“ behalten ihren lokalen Hilfslauf, damit ihr Verlauf nicht an Anthropic geht (Grund aus ADR 079). Der Auftrag nennt nur Codex.
- **Fallback nur, wenn keine `claude.exe` gefunden wird:** dann läuft der Hilfslauf wie bisher über Codex (Codex-Nutzer ohne Claude behalten ihr TL;DR). Ist Claude gefunden, aber nicht angemeldet, gibt es keinen Fallback; der Fehlersatz der Claude-Kommandozeile erscheint wie bei jeder Claude-Session (TL;DR-Fehler bzw. „Mini-Retro fehlgeschlagen: …“).
- **Die Plan-Regel nennt `model` statt `codex_model`:** `implementation_set_station_plan` ist ein Tauri-Befehl der Oberfläche, kein Werkzeug des Planers. Der Planer nutzt `implementation_create`/`implementation_set_phases`; dort trägt `model` bei `operating_mode: codex` die Codex-Kennung.
- **Aufwand-Vorgabe für Codex-Stationen aus dem Rating:** mechanisch `low`, standard `medium`, heikel `high` (Obergrenze `high` nach Saschas Regel). Nennt der Benutzer eine andere Stufe, gilt seine.
- **Kein neues ADR:** Nachträge in ADR 031 und ADR 079, wie im Auftrag verlangt. Höchste Nummer auf Platte ist 096, in geparkten Plänen ist keine reserviert.
- **Das Rust-Testen widerspricht der Profil-Regel „private: keine Tests“, der Auftrag verlangt es ausdrücklich.** Ein Test für die Abschnittsliste; läuft von Hand mit `cargo test` (wie die bisherigen).

## Korrektur am Auftrag (belegt, Stand 2026-12-10)

- **Die Kappung bei 30 000 liegt nicht an Codex.** Codex kürzt Shell-Ausgaben selbst bei 10 000 Tokens (Rollout-Messung: Ausgaben mit 26 551, 12 651, 19 688 Tokens Original behielten genau 10 000 Tokens, rund 39 500 Zeichen), mit Warnung `Warning: truncated output (original token count: N)` und Marke `…N tokens truncated…` in der Mitte. Die 30,0k der Retro stammen aus dem Verwalter: `standalone::tools::shortened` (`OUTPUT_MAX_CHARS = 30_000`, je 15 000 Zeichen Anfang und Ende), aufgerufen in `codex/items.rs:223` und `:332` für die Anzeige im Chat und damit für die Retro. Codex sah diese Ausgaben bis rund 40 000 Zeichen vollständig. Der Entwurfs-Satz „cut at about 30k without a warning“ ist deshalb falsch und wird in Phase 1 ersetzt.
- **Exit 1 bei vollständiger Ausgabe:** Stichprobe über alle 10 Rollouts vom 2026-12-10: 23 Aufrufe mit Exit 1, die sichtbaren (8) sind echte Exit-Codes (`rg` fehlt, `.git/index.lock` verweigert, Skript meldet selbst 1). Ein Wrapper-Artefakt durch `$ErrorActionPreference` oder `git`-stderr ist nicht belegt; es gibt keinen Satz dafür. Nur 8 von 23 angesehen.

## Konfidenz

- 🟡 **Verweigerter Zugriff auf `~/.claude/knowledge/topics/vault-zugriff.md`:** Rechte der Datei sind normal (gleiche wie `windows.md`), die Sandbox erlaubt Lesen überall (`root: read`), die Ursache ist offen. Check in Phase 1: ein echter `codex exec`-Lauf liest die Datei; die Phase legt den Satz je nach Ergebnis fest (beide Varianten stehen dort).
- 🟡 **Schreibende Git-Befehle unter Codex (Benutzer-Entscheidung 2026-12-10: mit in Phase 1):** `.git` steht in der Sandbox-Richtlinie auf „read“, in Rollouts scheitert `git add` an `index.lock`. Der Wortlaut des Satzes hängt an einer Probe in Phase 1 (`codex exec` im Test-Repository im Scratchpad); ohne Probe wäre er geraten.
- 🟡 **Die Probe in Phase 5 prüft nur eine Stichprobe von Aufrufen.** Ein sauberer Lauf beweist die Wirkung nicht endgültig; er zeigt, ob die drei benannten Fehlerarten ausbleiben.
- 🟡 **Hilfsläufe aus Codex-Sessions gehen künftig an Anthropic** (Haiku, zählt aufs Claude-Kontingent). Bewusste Folge des Auftrags, steht als Nachtrag in ADR 079.
- Fehlerklassen (Rust) geprüft: Release-only-Fehler greifen nicht (kein `cfg(debug_assertions)`-Modul betroffen); das Cargo-Beispiel-Manifest ist nicht betroffen.

## Finale Akzeptanzkriterien

- Die `developerInstructions` einer Codex-Station enthalten den Abschnitt „Tools in this environment“ direkt nach dem Fragewerkzeug-Hinweis und vor einem Zusatz aus `--append-system-prompt`.
- Ein Hilfslauf (TL;DR, Retro, Commit-Vorschlag, Berichts-Fazit) einer Codex-Session läuft über `claude.exe`; ohne gefundene `claude.exe` über Codex wie bisher.
- `befunde.md` und `session-<N>.md` nennen für Codex-Sessions die Codex-Kennung, für lokale Sessions das LM-Studio-Modell, für Claude-Sessions wie bisher den Claude-Namen.
- Der Planer-Skill verlangt `model` und `effort` für Codex-Stationen; ADR 031 und ADR 079 tragen die Nachträge.
- `pnpm check` grün, `cargo test --manifest-path src-tauri/Cargo.toml` grün, Probe-Auswertung in Phase 5 erfüllt.

## Follow-ups (nicht Teil dieses Plans)

- Verbrauch für Codex-Sessions: der Vorhabens-Verbrauch kennt nur Claude-Transkripte, Codex-Verläufe liegen als Rollout-JSONL unter `~/.codex/sessions/`. Eigener Plan.
- Zeilen der Fallen-Tabelle in `windows.md`, die für Codex nicht gelten, streichen (Regeldatei, vorher `regeldateien.md` lesen).
- Die Anzeige-Kürzung des Verwalters bei 30 000 Zeichen versteckt Ausgaben, die Codex vollständig sah, in Verlauf und Retro; Entscheidung, ob das Limit steigt, steht aus.

## Summary

Abgeschlossen und archiviert am 2026-12-10. Codex-Stationen erhalten Werkzeug-Hinweise für Windows und Vault. Hilfsläufe verwenden Claude, sofern die CLI vorhanden ist. Die Retro nennt das tatsächlich gewählte Modell. Der Planer setzt Modell und Aufwand für Codex-Stationen ausdrücklich. Die [Wirksamkeitsprobe](phase-5-probe.md#report-back) bestätigte den Anweisungsblock und das erfolgreiche TL;DR über Claude.

## Files touched

Codex-Anweisungen und -Proben unter `src-tauri/src/codex/`, Wahl des Hilfsprozesses unter `src-tauri/src/agents/claude/`, Modellanzeige in der Retro, ADR 031 und ADR 079 sowie der Planer-Skill.

## Commits

- `ad88bd9` Werkzeug-Hinweise für Codex-Stationen
- `e3bc856` Hilfsläufe von Codex-Sessions über Claude
- `13b04df` Tatsächliches Modell in der Retro
- `82afb0a` Explizite Wahl von Modell und Aufwand im Planer-Skill
- `8d63427` Messwerte der Wirksamkeitsprobe

## Deviations from plan

Der Abschluss wurde auf Wunsch mit offenem Kappungskriterium archiviert. Die Probe löste eine Kappung nach vollständiger Lektüre der 116-zeiligen Code-Landkarte aus. Das Probe-Release `v0.95.0` enthielt bereits den für die Probe nötigen Code.

## Follow-ups

- Lesehinweis für lange Markdown-Tabellen schärfen und die Wirksamkeitsprobe wiederholen.
- Die oben genannten Follow-ups zur Verbrauchserfassung und Ausgabekürzung bleiben offen.
