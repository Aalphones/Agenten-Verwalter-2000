# Phase 8 — `session-review` leitet Maßnahmen ab und prüft ihre Wirkung

Rating: standard. Ergebnis: der Skill `session-review` des Benutzers wertet Beleg und Vergleich aus, schlägt Maßnahmen an Skills und Anweisungen mit geschätzter Ersparnis vor, setzt nach jeder umgesetzten Maßnahme eine Marke und prüft beim nächsten Lauf die Wirkung früherer Marken. Diese Phase ändert keine Datei im Repository des Verwalters außer Plan und Doku.

## Kontext (vorher lesen)

- `~/.claude/knowledge/topics/regeldateien.md` (Inhalt, Ort, Spiegeln) und `~/.claude/knowledge/topics/skill-evolution.md` (Decision-Log `skill-evolution-log.md`).
- Der Skill liegt im Master `G:\Meine Ablage\U104_Agents\skills\session-review\` (`SKILL.md`, `WORK.md`); editiert wird dort, nie unter `~/.claude/skills/`.
- Heutiger Abschnitt „Vorhaben-Retro“ in `SKILL.md` (Schritte 1–5) und die Micro-Retro (private) mit dem Satz „Kein JSONL-Parsen“.
- Ausgabe von Phase 4: `verbrauch.md` (Querschnitt mit Marken und Wirkung), `verbrauch-<N>.md`, Werkzeuge `consumption_receipt`, `consumption_compare`, `consumption_mark`.
- Ausgabe von Phase 9: Werkzeuge `quota_history`, `context_probe`, `consumption_whatif`, `consumption_rules`; Abschnitte „Kontingent“ und „Regeldateien“ in `verbrauch.md`; `token_levers` der Mini-Retro in `befunde.md`.

## AK dieser Phase

1. `SKILL.md`, Abschnitt „Vorhaben-Retro“, hat einen Schritt „Verbrauch“: `<Ordner>/verbrauch.md` per Read lesen (direkter Pfad); je Hebel aus dem Katalog unten, der in den Zahlen auftaucht, ein Vorschlag mit Beleg (Zahl und Session aus `verbrauch.md`), betroffenen Skills/Anweisungen (Datei), Maßnahme und geschätzter Ersparnis = Kosten des Postens × erwarteter Anteil, in Dollar und Prozent des Vorhabens.
2. Derselbe Schritt prüft die Marken der letzten 30 Tage aus `verbrauch.md`: Wirkung unter −5 % → gewirkt; zwischen −5 % und +5 % → keine Wirkung, Maßnahme überdenken; über +5 % → verschlechtert, zurücknehmen erwägen; „zu wenig“ → offen lassen. Ergebnis als eigene Liste im Bericht.
3. Nach jedem umgesetzten Edit an einem Skill oder einer Anweisung ruft `session-review` `consumption_mark` mit `label` = „<Skill/Datei>: <Maßnahme in fünf Wörtern>“, sofern das Werkzeug verfügbar ist; sonst eine Zeile an den Benutzer, die Marke in der Vergleichsansicht zu setzen.
4. Micro-Retro (private) und `WORK.md`: steht `consumption_receipt` zur Verfügung, holt die Retro den Beleg der laufenden Session (Kurzfassung) und `consumption_compare` für die Stufe der Session und nutzt Hebel-Katalog und Wirkungsprüfung wie in AK 1–2; der Satz „Kein JSONL-Parsen“ bleibt — der Beleg kommt aus dem Werkzeug.
5. Eintrag im Decision-Log; Spiegeln nach `regeldateien.md` erledigt.
6. Der Schritt „Verbrauch“ nutzt die Werkzeuge aus Phase 9, sofern verfügbar: `consumption_whatif` für die geschätzte Ersparnis jedes Hebels (statt der Faustrechnung aus AK 1), `consumption_rules` für Hebel 2 und für „nie geladen“ (Kandidat zum Löschen oder Zusammenlegen), `quota_history` für einen Satz zum Kontingent-Trend, `context_probe` direkt nach einem Edit an CLAUDE.md, Output-Style oder Skill-Beschreibungen (Wirkung sofort, nicht erst nach 7 Tagen).

## Hebel-Katalog (wird so in den Skill übernommen, je Zeile: woran erkennbar → typische Maßnahme)

1. Grundlast hoch (Thema „Grundlast“ größer als der Median der Stufe oder Startkontext „über dem Üblichen“) → Systemwerkzeuge abschalten, Skill-Liste/Werkzeug-Listen kürzen, CLAUDE.md und importierte Topics straffen.
2. Skill groß × oft geladen (Skills-Tabelle: Tokens je Ladung × Ladungen; Thema „Anweisungen & Skills“) → Skill teilen (Kern + `references/`), selten Gebrauchtes auslagern.
3. Datei mehrfach gelesen („Mehrfach gelesen“, auch über Sessions) → Zeilenbereiche lesen, Inhalt in den Startauftrag oder die Übergabe.
4. Bilder teuer (Thema „Screenshots & Bilder“, große Mitschlepp-Zahl) → Prüfung per Unteragent mit Checkliste, höchstens ein Bild im Hauptverlauf.
5. Dateien schreiben teuer (große `Write`-Inhalte mitgeschleppt) → `Edit` statt `Write`, Entwürfe in Teilen.
6. Lange Sessions (Spitze „über dem Üblichen“, Cache lesen über 70 %) → früher zusammenfassen oder übergeben; Schwelle in den Einstellungen.
7. Cache neu geschrieben nach Pause → Stationen nicht über eine Stunde auf Rückfragen warten lassen; vorher übergeben.
8. Manager: Tickettexte groß oder wiederholt (Untergruppe „Tickets & Wiki lesen“) → gezielte Abfragen, Text einmal lesen; Pflege bündeln.
9. Review-Bericht teuer (Thema „Review-Bericht“, Bildschirme) → weniger Bildschirme und Notizen je Phase.
10. Opus in mechanischen Stufen (Modell-Anteil je Stufe) → Modellwahl im Plan anpassen.
11. Läufe des Verwalters teuer (Thema „Läufe des Verwalters“) → Ordnen/TL;DR seltener auslösen.

## Checkliste

- [ ] `SKILL.md`: Schritt „Verbrauch“ in „Vorhaben-Retro“ (AK 1–3, 6) samt Hebel-Katalog; Micro-Retro um AK 4 ergänzen; die `token_levers` aus `befunde.md` als Eingang des Schritts „Verbrauch“.
- [ ] `WORK.md`: Abschnitt Token-Effizienz um Beleg, Vergleich und Wirkungsprüfung (AK 4).
- [ ] Decision-Log-Eintrag; nach Edit per Werkzeug ist der Skill sofort gespiegelt (`regeldateien.md`).
- [ ] Plan-README: Report-Back mit den geänderten Abschnitten.

## Report-Back
