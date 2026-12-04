# Findings

Format: `- [ ] → Phase N: <Erkenntnis>` — offen, bis die genannte Phase sie aufgenommen hat.

- [x] → Phase 5: Der Core liefert keinen `ReportBlock::Figure` mehr in Stopps; Schaubilder kommen nur als `ReportPhase.figures` (Spur) und `ReportReview.figures`. Die Variante bleibt im Modell, das Frontend darf sie ignorieren. `ReportStop.weight` ist `None` bei Ordnungen ohne Gewicht und bei Stopps, die nach der Ordnung dazukamen; ein Risiko macht nur einen Stopp mit Gewicht zu `check` — die Regel „Risiko oder Befund steht unter Zu prüfen“ muss das Frontend selbst aus den Notizen und Befunden des Stopps ziehen.
- [x] → Phase 6: ADR 073 („Ordnung durch Haiku“) und Doku nachziehen: Schaubilder nicht mehr in Stopps, `result` ein Satz (160 Zeichen), Weg höchstens fünf Etappen, Gewicht je Stopp; `to_order` ohne Schaubilder.
