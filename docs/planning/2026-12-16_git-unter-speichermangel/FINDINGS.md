# Findings

Format: `- [ ] → Phase N: <Erkenntnis>` (offen) · `- [x] → Phase N: <Erkenntnis>` (eingearbeitet)

- [ ] → Phase 2: ADR 097 nennt unter „Commit-Suche“ nur „Befehle, die committen können“; die in Phase 2 festgelegte Regel dort konkret nachtragen.
- [ ] → Phase 3: `report::load` bricht bei einem endgültigen Git-Startfehler ab; das trifft auch das Fazit (`report::run_summary`), das dann nicht geschrieben wird und erst beim nächsten Anstoß entsteht. Beim Abschluss prüfen, ob das Fazit von selbst erneut angestoßen wird oder ein Hinweis fehlt.
