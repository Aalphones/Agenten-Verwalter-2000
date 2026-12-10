# Phase 1 — Codex-Zusatzblock „Tools in this environment“

Rating: standard.

## Kontext

- `src-tauri/src/codex/instructions.rs` ganz lesen (116 Zeilen): `QUESTION_TOOL_NOTE` (Zeile 23) und `sections()` (Zeile 41–66), dort `sections.push(QUESTION_TOOL_NOTE.to_owned());` in Zeile 58.
- `src-tauri/src/standalone/args.rs:43` (`parse`) für den Test; `src-tauri/src/implementation/tests.rs` als Muster für Rust-Tests dieses Projekts.
- ADR 079, Abschnitt „Anweisungspaket für Codex“ (`docs/decisions/079-betriebsart-je-session.md`).
- `docs/knowledge/codex-app-server.md`, Abschnitt Hooks, nur falls der Hooks-Satz geprüft werden muss.
- Fehlerklassen Rust: keine einschlägig (siehe README).

## Vorab-Probe (Pflicht vor dem Schreiben)

Der Satz zu `~/.claude/knowledge/` hängt an einer Messung. Aus dem Scratchpad: `codex exec --sandbox workspace-write --skip-git-repo-check -C <Scratchpad-Ordner> "Run in PowerShell: Get-Content -LiteralPath C:\Users\sasch\.claude\knowledge\topics\vault-zugriff.md -TotalCount 3 ; Get-Content -LiteralPath C:\Users\sasch\.claude\knowledge\topics\windows.md -TotalCount 3. Report the exact output or error of each."` (`codex.exe` unter `%USERPROFILE%\.vscode\extensions\openai.chatgpt-*\bin\windows-x86_64\`, jüngste Version). Ergebnis in den Report-Back.

- **Beide lesbar:** Satz 4 bleibt wie unten.
- **`vault-zugriff.md` verweigert, `windows.md` lesbar:** Satz 4 zweiter Teil lautet stattdessen: `Some files under ~/.claude/knowledge/ may be unreadable in this sandbox. If a read is denied, report it once and continue without that file; do not retry or look for a workaround.`
- **Beide verweigert:** derselbe Ersatz, und in den Report-Back die Ursache (Sandbox-Eintrag, ACL) mit Befund.

### Zweite Probe: schreibende Git-Befehle (Entscheidung des Benutzers vom 2026-12-10: kommt mit in den Block)

Beleg aus den Rollouts: die Dateisystem-Richtlinie führt `.git` des Arbeitsordners mit `access: read`, und `git add` scheiterte mit `Unable to create '…/.git/index.lock': Permission denied`. Probe im Scratchpad: Ordner anlegen, `git init`, Datei anlegen; dann `codex exec --sandbox workspace-write --skip-git-repo-check -C <Ordner> "Run git add x.txt and git commit -m probe in PowerShell. If it fails, report the exact error and whether a way to ask for approval exists. Do not work around it."`. Auszuwerten: scheitert es (ja/nein), und bietet Codex eine Freigabe-Anfrage an (Text der Rückmeldung). Satz 6 des Blocks lautet je nach Ergebnis:

- **scheitert, Freigabe-Anfrage möglich:** `Writing git commands (add, commit, push, checkout) can fail in the sandbox with "Permission denied" on .git/index.lock. Ask for approval to run them outside the sandbox; do not retry or work around it.`
- **scheitert, keine Freigabe-Anfrage möglich:** `Writing git commands (add, commit, push, checkout) fail in the sandbox with "Permission denied" on .git/index.lock. Report the failure once and leave the commit to the user; do not retry or work around it.`
- **gelingt:** Satz 6 entfällt; im Report-Back steht, dass der Beleg aus den Rollouts nur für Läufe mit anderer Sandbox galt.

## Der Block (Englisch, wie der bestehende Hinweis)

Neue Konstante `TOOLS_NOTE` unmittelbar nach `QUESTION_TOOL_NOTE`, Wortlaut:

```
# Tools in this environment

You have a shell (Windows PowerShell) and apply_patch, but no Read, Grep or Glob tool. Where instructions name Claude tools, translate them:
- Read / Grep / Glob: `Get-Content -LiteralPath <file> -TotalCount <n>` or `-Tail <n>`; a line range via `Select-Object -Skip <a> -First <b>`; `git grep -n` or `Select-String`; `Get-ChildItem`. `rg` is not installed.
- Shell output is cut at about 10k tokens, the middle first (marked "N tokens truncated"). Do not print whole files over about 300 lines: read the headings or a line range first. A cut output is not the whole file.
- Edit / Write: apply_patch. Do not rewrite files through PowerShell (encoding, line endings).
- vault_get takes only paths that vault_search returned (`_vault/...`). Files under `~/.claude/skills/` and `~/.claude/knowledge/` are plain files: read them with Get-Content.
- Hooks of the user run only before shell commands and apply_patch, not before MCP calls, reads or skills.
- <Satz 6 aus der zweiten Probe, falls sie einen ergibt>
```

Der Satz zu „tool output is cut … without a warning“ aus dem Auftrag-Entwurf entfällt (Codex warnt, siehe README). Zeile mit `\n`-Umbrüchen als Rust-Zeichenkette schreiben (Stil wie `QUESTION_TOOL_NOTE`: `\n` und `\`-Zeilenfortsetzung, Backticks unmaskiert).

## Checkliste

- [x] Beide Vorab-Proben gelaufen, Ergebnisse im Report-Back, Satz 4 und Satz 6 danach festgelegt.
- [x] `TOOLS_NOTE` in `instructions.rs` angelegt, in `sections()` direkt nach `QUESTION_TOOL_NOTE` und vor `appendix` eingefügt.
- [x] Doc-Kommentar von `sections()` (Zeilen 36–40) um „Hinweis zu den Werkzeugen“ ergänzt (Reihenfolge: … Hinweis zum Fragewerkzeug, Hinweis zu den Werkzeugen, Zusatz aus `--append-system-prompt`).
- [x] Rust-Test in `instructions.rs` (`#[cfg(test)] mod tests`): `AgentArgs` über `crate::standalone::args::parse(&[])` (liefert das einen Fehler, die kleinste Argumentliste, die `parse` annimmt); `home` = frisch angelegter leerer Ordner unter `std::env::temp_dir()`, `cwd` ebenso. Prüft: (1) ein Abschnitt beginnt mit `# Tools in this environment`; (2) er steht direkt hinter dem Abschnitt, der mit `# Asking the user` beginnt; (3) mit `append_system_prompt = Some("Zusatz")` steht er vor diesem Zusatz (letzter Abschnitt); (4) er enthält `apply_patch` und `` `rg` is not installed``.
- [x] ADR 079, Abschnitt „Anweisungspaket für Codex“: Reihenfolge-Aufzählung um den Hinweis ergänzen und einen Nachtrag-Punkt „2026-12-10“ mit den Messwerten (Codex kürzt bei 10 000 Tokens mit Warnung; die 30 000 Zeichen der Retro gehören der Verwalter-Anzeige) und dem Probe-Ergebnis zu `~/.claude/knowledge/`.
- [x] `docs/code-map.md`: nur wenn die Zeile zu `codex/instructions` die Abschnitte aufzählt, nachziehen.
- [x] `cargo test --manifest-path src-tauri/Cargo.toml instructions` grün; `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check.ps1` grün.
- [x] Commit nach `docs/conventions/commits.md`.

## AK

- `sections(...)` liefert den Abschnitt `# Tools in this environment` mit allen fünf Aufzählungspunkten, an der Position aus dem Test.
- Der Text enthält weder „30k“ noch „without a warning“.
- Satz 4 und Satz 6 entsprechen den Ergebnissen der Vorab-Proben; Satz 6 steht mit Wortlaut aus der Probe im Test (Prüfung auf `index.lock`), oder der Report-Back begründet sein Fehlen.

## Report-Back

- **Probe 1 (Wissensordner), `codex-cli 0.173.0-alpha.4.1`, Sandbox `workspace-write`:** `vault-zugriff.md` und `windows.md` beide verweigert („Zugriff verweigert“, danach „Pfad nicht gefunden“) → Satz 4 mit dem Ersatztext der Variante „beide verweigert“. Ursache: `knowledge/topics` ist eine Junction auf ein Cloud-Laufwerk (`H:\…`); die Verknüpfung ist belegt, dass die Sandbox sie nicht durchlässt nur indirekt (🟡). Skills unter `~/.claude/skills/` sind einfache Ordner; ihr Lesen in der Sandbox ist nicht geprobt. Satz 4 sagt deshalb „Skills: plain files“ und für den Wissensordner „may be unreadable“.
- **Probe 2 (Git):** `git add` scheitert mit `Unable to create '…/.git/index.lock': Permission denied`. `codex exec` erzwingt `approval: never` (auch mit `-c approval_policy="on-request"`), ob Codex um Freigabe bitten kann, ist dort nicht prüfbar. Die Sessions des Verwalters laufen mit `untrusted`/`on-request` (`codex/policy.rs`), deshalb gilt Variante „scheitert, Freigabe-Anfrage möglich“. 🟡 In einer Verwalter-Session nicht erprobt.
- **Geändert:** `src-tauri/src/codex/instructions.rs` (`TOOLS_NOTE`, in `sections()` nach dem Fragewerkzeug-Hinweis, Doc-Kommentar, drei Tests), ADR 079 (Reihenfolge und Nachtrag 2026-12-10), `docs/code-map.md` (Zeile `instructions`).
- **Geprüft:** `cargo test … codex::instructions` 3 von 3 grün; `scripts/check.ps1` Exit 0.
- **Abweichung:** der Test baut die Argumente mit `--model test --json-schema {}` statt `parse(&[])` (das liefert den Fehler „--model fehlt“); der Test hat einen eigenen kleinen `TempDir` wie `vault/library.rs`.
