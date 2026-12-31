# STATE

**Aktiver Plan:** [Cloud nur über Autark, Modellsuche, MCP-Anmeldung](docs/planning/2026-12-30_cloud-autark-mcp-anmeldung/README.md) — Phase 6 von 7 umgesetzt. Codex und Gemini nutzen die gemeinsame MCP-Anmeldung. Die Befehle für den Verwalter und für Claude sind verfügbar. Bindings, isolierter Claude-Konfigurationsaufruf und Prüfkette mit Exit-Code 0 bestanden. Nächster Schritt Phase 7 (MCP-Dialog, Archiv und Release 1.11.0). 🟡 Anmeldung und Agenten-Neustarts in der laufenden App ungeprüft. Phase 5 wurde mit lokaler Attrappe und öffentlichen Notion-Metadaten geprüft. Phasen 1 bis 4 in der laufenden App und gegen Venice ungeprüft.

**Zuletzt archiviert (Cloud-Modelle auch über Claude Code):** [docs/archive/2026-12/2026-12-29_cloud-ueber-claude-code.md](docs/archive/2026-12/2026-12-29_cloud-ueber-claude-code.md) (ADR 107, Migration 042) und [docs/archive/2026-12/2026-12-29_venice-abbrueche.md](docs/archive/2026-12/2026-12-29_venice-abbrueche.md) (ADR 106), Release `v1.10.0` — Prüfkette, 85 Tests und Läufe der echten `claude.exe` gegen einen nachgestellten Anbieter bestanden. 🟡 Kein Lauf gegen Venice, Oberfläche nicht angesehen.

**Zuletzt archiviert (Offene Cloud-Kosten schätzen):** [docs/archive/2026-12/2026-12-29_cloud-offene-kosten.md](docs/archive/2026-12/2026-12-29_cloud-offene-kosten.md) (ADR 105, keine Migration), Release `v1.9.1` — Prüfkette grün, Rechnung an einer Datenbank-Kopie bestätigt. 🟡 Oberfläche nicht angesehen; offen, ob Venice abgebrochene Anfragen berechnet und ob die Abbrüche seit `v1.9.0` ausbleiben.

**Zuletzt archiviert (Modellanbieter für Autark):** [docs/archive/2026-12/2026-12-26_modellanbieter/README.md](docs/archive/2026-12/2026-12-26_modellanbieter/README.md) (ADR 104, Migrationen bis 041), Release `v1.8.0` — alle sechs Phasen complete, Prüfkette grün, Prüffälle lokal mit JSON- und Stream-Antworten bestanden. 🟡 Laufende Desktop-Oberfläche und echter Anbieterversand sind ungeprüft (Follow-ups).

**Zuletzt archiviert (Gemini als Betriebsart):** [docs/archive/2026-12/2026-12-23_gemini/README.md](docs/archive/2026-12/2026-12-23_gemini/README.md) (ADR 103, Migration 037), Release `v1.7.0` — alle acht Phasen complete, Prüfkette, `cargo check --release` und 85 Tests grün. 🟡 Nicht in der laufenden App gelaufen; Sessions, Stationen und der umgebaute Codex-Weg zeigen sich erst im Betrieb (Follow-ups).

**Zuletzt archiviert (Bibliothek: Suchhinweis und Bausteine in der Mini-Retro):** [docs/archive/2026-12/2026-12-23_bibliothek-suchhinweis-bausteine.md](docs/archive/2026-12/2026-12-23_bibliothek-suchhinweis-bausteine.md) (kein ADR, keine Migration), Release `v1.6.0` — Phase complete, Prüfkette und 85 Tests (`cargo test --lib`) grün. 🟡 Nicht in der laufenden App gelaufen; ob Agenten wegen des Hinweises suchen, zeigt erst der Betrieb. `cargo test` ohne `--lib` bricht lokal beim Bauen der Proben ab (Follow-ups).

**Zuletzt archiviert (Mermaid: ein Kern für Bericht und Betrachter):** [docs/archive/2026-12/2026-11-29_mermaid-ein-kern/README.md](docs/archive/2026-12/2026-11-29_mermaid-ein-kern/README.md) (ADR 077, keine Migration), Release `v1.5.0` — alle drei Phasen complete, Prüfkette und beide Mermaid-Proben grün. 🟡 Nicht in der laufenden App angesehen; `alt x; y` im Sequenzdiagramm bleibt unlesbar (Follow-ups).

**Zuletzt archiviert (Pflicht-Werte, Fertigmeldung, Kennzahlen):** [docs/archive/2026-12/2026-12-22_pflicht-werte-fertigmeldung-kennzahlen/README.md](docs/archive/2026-12/2026-12-22_pflicht-werte-fertigmeldung-kennzahlen/README.md) (ADR 101, 102, Migrationen 035, 036), Release `v1.4.0` — alle vier Phasen complete, Prüfkette und 85 Tests grün. 🟡 Nicht in der laufenden App gelaufen; Prüfwege in den Report-Backs.

**Zuletzt archiviert (Dynamische Claude-Modellliste):** [docs/archive/2026-12/2026-12-22_claude-modellliste.md](docs/archive/2026-12/2026-12-22_claude-modellliste.md), Release `v1.3.0` — alle drei Phasen complete, Prüfkette grün. 🟡 Auf Wunsch abgeschlossen; Wiederaufnahme einer Session mit konkreter Version und gemeldete Kontextgröße einer älteren Version sind ungeprüft.

**Zuletzt archiviert (Speichermangel abfangen):** [docs/archive/2026-12/2026-12-22_speichermangel-abfangen/README.md](docs/archive/2026-12/2026-12-22_speichermangel-abfangen/README.md) (ADR 098, 099, 100, keine Migration), Release `v1.1.0` — alle drei Phasen complete, Prüfkette grün. Diagnose-Protokoll `verwalter.log`, Anzeige lädt sich nach einem Ausfall von WebView2 selbst neu, Speicherbremse hält automatische Starts ab 85 %, Obergrenze laufender Stationen. 🟡 Nicht in der laufenden App gelaufen; Prüfwege in den Follow-ups.

**Zuletzt archiviert (Git unter Speichermangel):** [docs/archive/2026-12/2026-12-16_git-unter-speichermangel/README.md](docs/archive/2026-12/2026-12-16_git-unter-speichermangel/README.md) (ADR 097, Migration 034), Release `v0.99.0` — alle drei Phasen complete, Prüfkette grün. Git-Starts zeigen keine Windows-Fehlerfenster mehr und werden bei Speichermangel wiederholt, Lücken melden Changes, Git-Zustand und Bericht als „… ist unvollständig …“, Changes und Git-Zustand laden nur nach Änderungen, verpasste Commit-Suchen werden nachgeholt. 🟡 Nicht in der laufenden App gelaufen; Fehlermodus und Fensterfreiheit sind erst im Betrieb belegbar (Prüfwege in den Follow-ups).

**Zuletzt archiviert (Codex-Anweisungen):** [Abschluss](docs/archive/2026-12/2026-12-10_codex-anweisungen/README.md) — auf Wunsch abgeschlossen. 🟡 Die Probe bestätigte den Anweisungsblock und den TL;DR-Hilfslauf über Claude. Das Kappungskriterium blieb offen. [Auswertung](docs/archive/2026-12/2026-12-10_codex-anweisungen/phase-5-probe.md#report-back)

**Zuletzt archiviert (Phasenkarte mit Auftrag, Abschluss und Verbrauch):** [docs/archive/2026-12/2026-12-09_phasenkarte-details/README.md](docs/archive/2026-12/2026-12-09_phasenkarte-details/README.md) (ADR 096, Migration 033), Release `v0.94.0` — alle drei Phasen complete, Prüfkette grün. 🟡 Nicht in der laufenden App angesehen; Optik gegen den Entwurf, Aufklappen von Auftrag und Bericht und die Summenzeile sind ungeprüft.

**Zuletzt archiviert (Modell der Fix-Runde je Phase):** [docs/archive/2026-12/2026-12-09_fix-runden-modell.md](docs/archive/2026-12/2026-12-09_fix-runden-modell.md) (ADR 095, Migration 032), Release `v0.93.0` — beide Phasen complete, Prüfkette und 18 Tests grün. 🟡 Nicht in der laufenden App gelaufen; ob Sonnet heikle Befunde ausreichend fixt, zeigt erst der Betrieb (Verbrauch der Fix-Runden mit `consumption_compare` prüfen).

**Zuletzt archiviert (Notizen in der Fertigmeldung):** [docs/archive/2026-12/2026-12-08_notizen-in-fertigmeldung.md](docs/archive/2026-12/2026-12-08_notizen-in-fertigmeldung.md) (ADR 092, keine Migration), Release `v0.92.0` — beide Phasen complete, Prüfkette und Rust-Tests grün. 🟡 Nicht in der laufenden App gelaufen; ob Agenten `notes` ohne erneutes Laden des Schemas nutzen, zeigt erst der Betrieb.

**Davor archiviert:** [Jeder Schritt nachvollziehbar](docs/archive/2026-12/2026-12-08_jeder-schritt-nachvollziehbar/README.md), ADR 093. Hintergrund- und Vordergrundbefehle zeigen verfügbare Live-Ausgaben, Unteragenten-Schritte ihre gespeicherte Eingabe und Ausgabe. 🟡 Abschluss auf Wunsch ohne weitere Laufzeitprobe. Die Darstellung in der Desktop-App und die Lieferung aller Kindereignisse sind ungeprüft.

**Zuletzt archiviert (Design-Baukasten):** `docs/archive/2026-12/2026-12-07_design-baukasten/` — Phasen 1–11 complete; Probe-Entwurf 11,2 KB mit 31 Zeilen CSS und 66 Zeilen Skript, 18 KB Pflichtlektüre; `design_*` waren in der Probe-Session nicht angeboten (Weg von Hand). 🟡 Phasen 8–9 nur per Prüfkette belegt, nicht in `pnpm tauri dev` durchgeklickt. Follow-ups in der README.

**Zuletzt archiviert (Review-Bericht als Präsentation):** `docs/archive/2026-12/2026-12-04_bericht-praesentation/` (ADR 089, Migration 030), Release `v0.88.0` — alle sechs Phasen complete, finale AK am Code abgeglichen, Prüfkette grün; in der laufenden App nicht angesehen, Anstoß des Fazits dort nicht erprobt. Follow-ups in der README.

**Zuletzt archiviert (Berichts-Notizen am Plan-Ordner):** `docs/archive/2026-12/2026-12-04_bericht-plan-ordner.md` (ADR 088, keine Migration), Release `v0.87.3` — Prüfkette grün, per `report-probe` gegen eine Datenbank-Kopie belegt; nicht in der laufenden App gelaufen. Follow-ups im Plan.

**Zuletzt archiviert (mehrfach vorhandene Berichts-Pfade):** `docs/archive/2026-12/2026-12-03_bericht-relative-pfade.md` (ADR 086, keine Migration), Release `v0.87.1` — Prüfkette grün, per `report-probe` gegen eine Datenbank-Kopie belegt; nicht in der laufenden App gelaufen. Follow-ups im Plan.

**Zuletzt archiviert (Codex-Lücken):** `docs/archive/2026-12/2026-12-03_codex-luecken/` (keine Migration), Release `v0.87.0` — alle drei Phasen complete; Datei-Hooks, Aufgabenliste und die Zeilen für Unteragent, Bild und Warten per Prüfkette und Proben belegt, Aufgabenliste und neue Zeilen nicht in der laufenden App angesehen. Follow-ups in der README.

**Zuletzt archiviert (Speicheranzeige unter Linux):** `docs/archive/2026-12/2026-12-03_speicheranzeige-linux.md` (ADR 085, keine Migration), Release `v0.86.0` — beide Phasen complete; Prüfkette und CI-Kompilierung für Linux grün, auf keinem Linux-Rechner gelaufen. Follow-ups im Plan.

**Zuletzt archiviert (Stufe je Station):** `docs/archive/2026-12/2026-12-03_stations-stufe/` (ADR 083, Migration 029) — alle drei Phasen abgeschlossen. Planer-Skills im Master aktualisiert und lokal gespiegelt. Laufzeitbelege für Start, Karte und Modellmenü stehen aus.

**Zuletzt archiviert (Mitgelieferte Standard-Skills):** `docs/archive/2026-12/2026-12-03_standard-skills.md` (ADR 084, keine Migration), Release `v0.84.0` — beide Phasen complete; Prüfkette grün, die fünf Namen per `claude -p` mit Platzhalter-Text im Arbeitsordner belegt; nicht in der laufenden App gelaufen, Codex und Autark nur am Code gelesen. Follow-ups im Plan.

**Ältere Abschlüsse und die Reihenfolge der früher geparkten Pläne:** [docs/archive/state-verlauf.md](docs/archive/state-verlauf.md) — nur bei Bedarf lesen.

**Folgepläne nach der Bibliothek** (je eigener Plan, erst im Detail planen, wenn er dran ist). Reihenfolge, je eigener Plan, erst im Detail planen, wenn er dran ist — Grundlage samt Skizzen: `docs/konzept-vault.md`: Zusammenarbeit der Stationen (Nachrichten, Suche in früheren Sessions, Migration 022) → semantische Suche mit lokalem ONNX-Modell (Modell-Probe zuerst) → Wissenskandidaten aus Retros.

**Außerhalb der geparkten Pläne:** nächster Folgeplan nach `docs/konzept-vault.md` (Zusammenarbeit der Stationen), erst im Detail planen, wenn er dran ist.

**Reserviert:** ADR 059 und 060 sowie Migration 019 vergeben und umgesetzt; ADR 063 vergeben (Weiter nach dem Kontingent-Limit); ADR 064 vergeben und umgesetzt (Plan-Änderung ohne Freigabe, ungetestet in der echten App, nicht committet).

**Prüfkette auf diesem Rechner:** `VsDevCmd.bat -arch=amd64` von VS 2022 Build Tools (MSVC ab 14.4x), `%USERPROFILE%\.cargo\bin` im PATH; kein CMake, kein LLVM nötig.

**Außerdem offen:** Kommt dort eine neue Herkunft dazu, braucht `skillUseKey` (`src/features/skills/skillUses.ts`) und `db/skill_uses.rs` einen eigenen Fall. Dessen generiertes `codex-probe.cjs` ist gezielt aus ESLint ausgeschlossen; `pnpm check` bleibt grün. Keine Smoke-Checklisten mehr: getestet wird im laufenden Betrieb, Releases folgen dem Plan-Abschluss ohne Abnahme.

**Linux-Laufzeitnachweis offen:** `linux-pfade` ist nur per Prüfkette belegt, nicht auf Linux/macOS gelaufen.

## Offen

- Alle archivierten Pläne sind bis `v0.30.0` ausgeliefert. Die Smoke-Abschnitte in den archivierten Plänen sind Altbestand und werden nicht mehr abgearbeitet.
- **Vorschläge aus der Vorhaben-Retro „Review-Bericht“ (2026-11-27):** (1) PATH beim Start einer Session frisch aus der Windows-Registry lesen (Benutzer + System): der Verwalter reicht heute seinen eigenen PATH weiter, darin fehlt `~/.cargo/bin`, obwohl der Benutzer-PATH es hat — 4 von 8 Stationen mussten ihn je Aufruf nachziehen. (2) Startkontext mitgeben: Git-Status, Kopf von STATE.md und Inhalt des Planordners stehen im Stations-Auftrag, statt dass jede Station sie mit 2 bis 7 Aufrufen einsammelt (alle 10 Sessions). (3) Die Mini-Retro führt Aussagen über eigene Aufrufe (gepusht, gemeldet, Prüfkette grün) nicht als „ohne Beleg“, weil der Verlauf keine Aufrufe zeigt; nachgeprüfte Stichproben stimmten alle, Belege liegen in `spur-<N>.md`.
- **ADR-Nummern:** Changes-Review 015, Claude Code lokal 016, Autark 017, „Ordner ohne Git“ 018 (Sidebar hat 019 bekommen), Innere Repositories 020, Claude-Konto 021, Scratchpad im Workspace 022, Dateiverweise im Chat 023, MCP-Anmeldung 024, Git-Werkzeuge 025, Artefakte 026, Session-Übergabe 027, Vorhaben-Retro 028, Archiv-Suche 029, Browser-Zugriff 030, Codex 031, Wartet auf Skript 032, Warnhinweise 033, Kommentare an Artefakt und Bild 035, Ohne Fundstelle 036, Parallele Sessions 037, Skill-Kassensturz 039, Automatisch weiter 040, Werkzeug-Details 042, Unveränderte Zeilen 043, Umgebung 038 (vergeben); Nebenfragen 044 (reserviert).
