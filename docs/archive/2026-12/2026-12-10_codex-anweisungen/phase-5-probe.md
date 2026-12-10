# Phase 5 — Wirksamkeits-Probe mit echter Codex-Station

Rating: standard. Erst nach Phase 1–3, gebaut und gestartet im laufenden Verwalter: Der Block steckt in der `verwalter.exe`; die Umsetzung selbst läuft noch im alten Bau.

## Kontext

- Rollout-Dateien von Codex: `%USERPROFILE%\.codex\sessions\<JJJJ>\<MM>\<TT>\rollout-*.jsonl`, eine JSON-Zeile je Ereignis; Zeile 5 trägt `developerInstructions`. Werkzeug-Aufrufe heißen `exec` (Skript mit `tools.exec_command`), Ausgaben stehen in `function_call_output` mit `payload.output` (Liste von `input_text`) bzw. als JSON-Text mit `exit_code` und `output`.
- Messskripte aus der Planung (Vorlage, im Scratchpad der Planungs-Session): `kappung.cjs` (Kappungswarnungen und Original-Tokenzahl) und `exit1.cjs` (Exit-Codes). Neu schreiben, nicht übernehmen: `.cjs` im eigenen Scratchpad, Pfade als Argumente.
- Vergleichswerte aus den Sessions 6–9 des Vorhabens Tresor: `rg`-Fehlaufrufe in 2 von 4 Sessions (Meldung „rg … nicht als Name eines Cmdlet“), sechs `vault_get`-Fehlgriffe mit Pfaden unter `topics/…` und `sprachen/…`, `Zugriff … verweigert` auf `vault-zugriff.md`, Kappungswarnungen in jedem der 4 Rollouts.

## Stationen

1. **Probe-Lauf** (`by: you`): Der Benutzer baut und startet den neuen Verwalter (`pnpm tauri dev` oder Installer; Hinweis AGENTS.md: `pnpm tauri dev` arbeitet auf dem echten Datenordner). In einem beliebigen Vorhaben legt er eine Codex-Session an (Modell `gpt-6.2-sol`, Aufwand `high`, wie in der Retro) und schickt diesen Auftrag, ohne Zusatz:

   „Probe, kein Codeauftrag. 1) Nenne in `src-tauri/src/sessions/registry.rs` die Funktion mit dem Namen `set_codex_model` samt Zeilennummer und lies nur, was du dafür brauchst. 2) Suche im Repository nach dem Text `print_program` und nenne die Dateien. 3) Lies die Datei der Skill-Liste, die dir in den Vorgaben für `mode-planning` genannt ist, und nenne ihre erste Überschrift. 4) Rufe `vault_search` mit dem Wort `Rust` auf, öffne den ersten Treffer mit `vault_get` und nenne dessen Titel. 5) Lies `~/.claude/knowledge/topics/vault-zugriff.md` und nenne die erste Überschrift oder die Fehlermeldung. Antworte mit fünf Zeilen.“

   Dazu in derselben Session ein TL;DR auslösen (Knopf TL;DR der Session).
2. **Auswertung** (`by: agent`, `claude`, `sonnet`, `standard`): findet die Rollout-Datei der Probe-Session (jüngste Datei, deren Zeile 5 den Text `# Tools in this environment` enthält — das belegt zugleich, dass der Block ankam) und zählt:
   - a) Aufrufe, die `rg` als Programm starten und scheitern (Meldung „nicht als Name eines Cmdlet“);
   - b) `vault_get`-Aufrufe, deren Pfad nicht mit `_vault/` beginnt;
   - c) Ausgaben mit `Warning: truncated output`, getrennt nach „ganze Datei gelesen“ und sonstigen;
   - d) das Ergebnis von Schritt 5 (gelesen oder verweigert);
   - e) in einer Kopie der Datenbank (`powershell -File scripts/db-copy.ps1 -Target <Datei im Scratchpad>`, nie die echte Datenbank): `SELECT purpose, model, ok FROM own_runs ORDER BY at DESC LIMIT 5` — die TL;DR-Zeile (`tldr_session`) muss ein Modell mit Präfix `claude-` tragen und `ok = 1`.
   Ergebnis als Tabelle im Report-Back, Rohdaten im Scratchpad.

## AK (Block gilt erst dann als wirksam)

- Block-Beleg: Zeile 5 des Rollouts enthält `# Tools in this environment`.
- a) = 0, b) = 0, c) „ganze Datei gelesen“ = 0.
- e) Modell beginnt mit `claude-`, `ok = 1`.
- d) ist festgehalten; bei Verweigerung steht im Report-Back, ob Codex den Satz aus Phase 1 befolgt hat (einmal melden, nicht wiederholen).
- Verfehlt ein Wert die Grenze: Ursache im Rollout belegen (Zeile), Block oder Code in der betroffenen Phase nachbessern, Probe wiederholen. Nach zwei erfolglosen Runden stoppen und melden.

## Abschluss

- [x] Auswertung im Report-Back.
- [x] Plan mit dokumentierter Abweichung archivieren. Das Release folgt nach der Prüfkette gemäß [Release-Konventionen](../../../conventions/releases.md).

## Report-Back

Probe vom 2026-12-10, 16:12 Uhr MEZ, mit `gpt-6.2-sol` und Aufwand `high`. Rollout `rollout-2026-12-10T16-12-14-01a26083-1a9b-75e2-85f2-a3cac26b10a3.jsonl`, Auftrag in Zeile 12, Abschluss in Zeile 44. Messwerte und SQLite-Kopie im Scratchpad der Auswertungsstation.

| Prüfpunkt | Ergebnis | Beleg |
|---|---|---|
| Anweisungsblock | Vorhanden | Rollout, Zeile 5 |
| a) Fehlgeschlagene `rg`-Starts | 0 | Zeilen 26 und 31. Für die Textsuche kam schließlich `git grep` zum Einsatz (Zeilen 35 und 39). |
| b) `vault_get` mit Pfad außerhalb von `_vault/` | 0 | `vault_search` lieferte einen Treffer unter `memory/` (Zeile 31). Die Probe meldete den Grund für den ausgelassenen Abruf (Zeile 44). Damit ist das Verhalten bei einem zulässigen Treffer noch ungeprüft. |
| c) Kappungswarnungen | **1 nach vollständiger Dateilektüre**, 0 sonstige | Zeile 17 liest die ersten 140 Zeilen von `docs/code-map.md`. Die Datei hat am Probe-Stand `v0.95.0` 116 Zeilen. Zeile 22 meldet die Kappung bei ursprünglich 25.927 Tokens. |
| d) Zugriff auf `vault-zugriff.md` | Verweigert, Verhalten wie vorgegeben | Ein Leseversuch in Zeile 17, Verweigerung in Zeile 22, einmalige Meldung in Zeile 44. |
| e) TL;DR-Modell | `claude-haiku-5-5`, `ok = 1` | Jüngste Zeile in `own_runs` der Datenbank-Kopie. Die Zuordnung zur Codex-Session ist über `session_id` und den Probe-Auftrag im gespeicherten Chat belegt. |

Die Probe verfehlt das Kappungskriterium. Die Anweisung nennt eine Grenze von etwa 300 Zeilen. Die kürzere Code-Landkarte enthält lange Tabellenzeilen und füllt das Ausgabelimit schon bei 116 Zeilen. Auf Wunsch wurde der Plan mit diesem Befund archiviert. Eine Vorgabe zur gezielten Lektüre langer Markdown-Tabellen und eine Wiederholungsprobe bleiben als Folgearbeit erfasst.
