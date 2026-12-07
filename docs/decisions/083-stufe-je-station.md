# ADR 083 · Stufe je Station

Status: entschieden

Eine Station kann die Stufe `mechanisch`, `standard` oder `heikel` tragen. Die Stufe ist Teil der Station und bleibt beim Modellwechsel erhalten. Fix-Runden übernehmen sie von der Vorbildstation, erneute Reviews von der meldenden Station. Migration 029 ergänzt die optionale Spalte. Bestehende Stationen ohne Stufe behalten ihr bisheriges Startverhalten.

Beim Start in der gewählten oder geerbten Betriebsart hat ein ausdrücklich geplantes Modell Vorrang. Danach folgt die Empfehlung der Stufe, schließlich das geerbte Modell. Claude empfiehlt Sonnet für `mechanisch` und `standard` sowie Opus für `heikel`. Opus Plan wäre dort zu schwach, weil es außerhalb des Planungsmodus mit Sonnet umsetzt; mit Sonnet brauchten heikle Phasen im Schnitt 1,75 statt 1,14 Fix-Runden. Codex empfiehlt für diese Stufen jeweils das Modell mit der höchsten numerischen Version in der Familie Luna, Sol oder Astra. Fehlt diese Empfehlung, nennt der Session-Verlauf den Grund. Die Stufe bestimmt die Modellwahl. Betriebsart und Denkaufwand folgen den bisherigen Einstellungen. Lokale Betriebsarten verwenden ihre bisherige Modellwahl.

Der Core liefert die Claude-Empfehlung mit der Station und markiert die Codex-Empfehlungen in der Modellliste. So verwendet die Oberfläche dieselbe Zuordnung wie der Start.
