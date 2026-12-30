# ADR 108 — Cloud-Modelle laufen nur über Autark

**Status:** angenommen · **Datum:** 2026-12-30 · ersetzt [ADR 107](107-claude-code-mit-cloud-modell.md)

**Kontext:** Seit ADR 107 lief ein Cloud-Modell wahlweise in Autark oder, über eine eigene Brücke zwischen den beiden Schnittstellenformaten, in Claude Code. Der Benutzer will nur noch einen Weg.

**Optionen:** beide Wege behalten · die Brücke behalten, aber nicht mehr anbieten · die Brücke entfernen.

**Entscheidung:** Die Brücke entfällt ersatzlos. Eine Cloud-Wahl setzt immer die Betriebsart `standalone`. Migration 043 stellt noch nicht begonnene Cloud-Ziele um; Folge-Sessions und Folgestationen einer alten Vorlage übernehmen `standalone`.

**Konsequenzen:** Sessions, deren Verlauf in Claude Code liegt, bleiben lesbar, senden aber nicht mehr. Die CHECK-Regel aus Migration 042 erlaubt `claudeCodeLocal` mit Cloud-Wahl weiterhin, weil diese Zeilen ihren Wert behalten. LM Studio über Claude Code bleibt unverändert.
