# 109 — MCP-Anmeldung im Verwalter

Angenommen am 31.12.2026 als Ergänzung zu [ADR 070](070-mcp-server-verwalten.md).

- Der HTTP-Client nutzt die [MCP-Autorisierung](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization) mit eigener Client-ID oder automatischer Registrierung. Der Verwalter hostet kein öffentliches Client-Dokument.
- Die geprüfte Server-Adresse ohne Fragment bestimmt die Ressource und den Eintrag im Windows-Anmeldespeicher. Gleiche Adressen teilen eine Anmeldung. Ein eigener Authorization-Header hat Vorrang.
- Der lokale Rückruf prüft zuerst den Zufallswert und danach den Aussteller. PKCE mit S256 bindet den Code an den Anmeldeversuch.
- Eine leere Sperrdatei je Adresse schützt Lesen, Erneuern und Abmelden über Prozessgrenzen hinweg. Der Kopf im Windows-Anmeldespeicher wechselt erst, wenn alle Teile der neuen Generation geschrieben sind.
- Autark wiederholt eine abgewiesene Anfrage einmal nach der Erneuerung. Bei ungültiger Freigabe löscht der Verwalter die Anmeldung, bei Netzfehlern behält er sie.
- Abmelden löscht lokal und meldet getrennt, ob der Aussteller den Widerruf bestätigt hat. Claude verwaltet seine Anmeldung selbst.
