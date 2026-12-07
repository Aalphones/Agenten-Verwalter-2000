# Phase 11 — Probe-Entwurf mit Verbrauchsbeleg

## Kontext

- `facepass/.claude/skills/project-design/SKILL.md` (Stand nach Phase 10) — die Probe folgt ihm wörtlich
- Vorlage der Probe: `facepass/app/docs/design/nachpruefung-buendel/Buendel Entwurf.html` (nur lesen, um Inhalt und Fachbegriffe zu übernehmen)
- Ausgangszahlen: README dieses Plans, erster Absatz

## Auftrag

1. Den Entwurf „Nachprüfung Bündel“ nach dem neuen Ablauf als Muster „Liste mit Detail“ neu bauen: `design_create ziel=app/docs/design/nachpruefung-buendel-probe muster=liste-detail theme=docs/_design/verwaltung/theme.css` (Pfad relativ zum facepass-Repository nach Kontrakt); Prüfung mit `design_check`, Bildurteil mit `entwurfspruefer`.
2. Jedes vermisste Bauteil oder jede Regel als `design_propose`, nicht als eigenes CSS über die Grenze hinaus.
3. Am Ende `consumption_receipt` (voll) der eigenen Session; im Report-Back: Startkontext, gelesene Bytes vor dem ersten Schreiben (Summe der Read-/`vault_get`-Ergebnisse), Größe des Entwurfs, Zeilen eigenes CSS und Skript, Kosten — neben den Ausgangszahlen. Die Zahlen auch in die Summary der Plan-README.
4. Nicht committen; der Probe-Ordner bleibt unversioniert liegen, Sascha entscheidet.

## AK

- Vor dem ersten Schreiben höchstens 20 KB Regeltext gelesen; kein Lesen von Galerie oder `kit/*.css`.
- Eigenes CSS höchstens 60, eigenes Skript höchstens 150 Zeilen; `design_check` ohne Befund.
- Verbrauchsbeleg und Vergleich stehen in Report-Back und Plan-README.

## Report-Back

Status: complete. Zahlen und Vergleich: Summary in `README.md`. Abweichung: `design_*` nicht angeboten, Weg von Hand; Bildurteil teils offen (siehe README).
