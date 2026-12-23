# ADR 095 — Modell der Fix-Runde je Phase

**Status:** angenommen · **Datum:** 2026-12-09 · schränkt [ADR 057](057-modell-und-aufwand-der-station.md) ein (Fix-Runden erben Modell und Aufwand)

## Kontext

Meldet ein Review `fix_needed`, hängt der Verwalter eine Fix-Runde an. Sie übernimmt Betriebsart, Modell, Aufwand, Stufe und Skill der letzten Station „Umsetzung“ der Phase (sonst „Abschluss“, sonst `implement` auf Sonnet). In einer heiklen Phase läuft die Umsetzung auf Opus, also auch jede Fix-Runde, obwohl das Abarbeiten einer fertigen Befundliste keine Opus-Arbeit ist. Der Plan hatte kein Feld, um das zu ändern.

## Optionen

- **(a) Fix-Runden fest auf Sonnet** — verworfen: nimmt dem Planer die Wahl; eine Phase, deren Befunde schwer sind, bekäme ein zu schwaches Modell.
- **(b) Optionales Feld `fix_model` je Phase** — gewählt.
- **(c) Lassen** — verworfen: heikle Phasen kosten jede Fix-Runde Opus-Verbrauch ohne Nutzen.

## Entscheidung

`implementation_create` und `implementation_set_phases` nehmen je Phase `fix_model` an (fable, opusplan, opus, sonnet, haiku); ein unbekannter Name scheitert mit `phases[i].fix_model: unbekanntes Modell …`. Ist es gesetzt, läuft die Fix-Runde mit diesem Modell und ausdrücklich der Betriebsart Claude (ein geerbtes Codex-Modell würde das Claude-Modell wirkungslos machen); Aufwand, Stufe und Skill bleiben die der Vorlage. Das gilt auch für die zweite Fix-Runde und für den Notfall ohne Vorlage (statt Sonnet). Die erneute Review-Station bleibt von `fix_model` unberührt. Ohne Angabe ändert sich nichts.

`implementation_set_phases` übernimmt das Feld auch für begonnene Phasen; fehlt es dort, wird es geleert (die Liste ersetzt vollständig). `implementation_describe_phase` lässt es unverändert. Die Karte zeigt das Feld nicht; die Fix-Runde zeigt ihr Modell, sobald sie eingehängt ist. `implementation_get` mit `details` liefert es in der Phase mit.

## Konsequenzen

- Migration 32: Spalte `fix_model` an `implementation_phases`, bestehende Zeilen bleiben `NULL`.
- Nur Claude-Modelle; ein Fix-Modell für Codex oder LM Studio gibt es nicht.
- Das erneute Review hat ein eigenes Feld `followup_review_model` bekommen (Migration 35), weil es nur die Vorbefunde und den Fix prüft: gesetzt läuft es mit diesem Modell in der Betriebsart Claude, Aufwand, Stufe, Skill und Auftrag bleiben die der meldenden Station; es gilt für Review und Merge-Review und verhält sich bei `implementation_set_phases` wie `fix_model`.
- 🟡 Ein schwächeres Modell kann einen schweren Befund schlechter beheben; das erneute Review fängt es ab, kostet dann aber eine der zwei Fix-Runden.
