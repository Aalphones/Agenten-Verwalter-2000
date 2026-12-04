# 089 — Review-Bericht als Präsentation

**Kontext:** 93 Phasen mit Bericht tragen 524 Erklärungen, 114 Risiken und 164 Befunde, gut 8 Notizen je Phase, dazu nur 9 Schaubilder; die Phasenseite zeigt jeden Stopp mit aufgeklapptem Code. Der Benutzer sieht nicht in zehn Sekunden, was sich im System geändert hat. Entwurf und Plan: `docs/planning/2026-12-04_bericht-praesentation`.

**Optionen:** Sonnet statt Haiku ordnet jede Phase (verworfen: teurer je Phase, und die Ordnung ist kein Urteil über Wirkung) · ein Schaubild je Phase als Pflicht (verworfen: erzwingt erfundene Bilder; ein Schaubild nur, wenn sich ein Ablauf oder die Grenzen zwischen Modulen ändern) · Schlagzeile und Schwere von der Station, Gewicht von Haiku, Fazit von Sonnet.

**Entscheidung:** Die Station nennt je Notiz eine Schlagzeile (`headline`, Pflicht, 1–80 Zeichen) und je Befund eine Schwere (`severity`: `must`, `should`, `minor`, Pflicht bei `kind: "finding"`, sonst abgelehnt); sie weiß am besten, was sich ändert und wie schwer ein Mangel wiegt. Haiku gewichtet später die Stopps (Phase 2), Sonnet schreibt das Fazit der Umsetzung (Phase 3). Die Anweisung an die Stationen (`report_prompt`) verlangt je Wirkung eine Erklärung statt je Arbeitsschritt. Migration 030 legt `report_entries.headline`, `report_entries.severity` und `report_summaries` an.

**Konsequenzen:** Ältere Einträge behalten `NULL` und bleiben lesbar; die Oberfläche leitet dort die Schlagzeile aus dem ersten Satz ab. Eine Station, die `headline` vergisst, bekommt eine Ablehnung und ruft erneut auf; das kostet einen Aufruf, hält aber das Feld gefüllt. Die Schwere ist die Einschätzung der Review-Station und keine geprüfte Größe.
