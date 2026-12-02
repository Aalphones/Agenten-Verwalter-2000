# Anlagen des Plans

| Datei | Wozu | Ansehen |
|---|---|---|
| `entwurf-modellwahl.html` | Verbindlicher Entwurf für die Phasen 7 und 8, freigegeben am 30.11.2026 mit Variante A (Umschalter im Reiter Lokal) | im Browser öffnen; Leiste oben (gehört nicht zur App): Ansicht (Eingabeleiste, Neues Vorhaben, Station, Einstellungen, Kontingent), Session neu/gestartet, Codex eingerichtet/fehlt, LM Studio Modell geladen/keins geladen/läuft nicht, Reiter Lokal A/B, Kontingent geladen/Codex-Fehler, Breite 390/860/1366/Voll, Thema, ⓘ Aufgabe. Startzustand per Adresse, z. B. `?view=station&started=0&codex=0&bar=0&theme=light` |
| `codex-probe.cjs` | Probe gegen `codex app-server` ohne Verwalter (Phasen 3–5) | Aufruf im Kopf der Datei |

**Entwurf:** Farbwerte sind die Hex-Werte der Tokens aus `src/styles/theme.css` (Stand 30.11.2026); Bauteile nachgebaut nach `ModelMenu.css`, `Popover.css`, `EffortDots.css`, `StationModelChip.css`, `StationCard.css`, `UsagePopover.css`, `UsageButton.css`, `Composer.css`. Echt: Codex-Modelle (`model/list`), Codex-Abo „Free“, LM-Studio-Kennungen. Beispielwerte: Prozente, Uhrzeiten, geladenes Modell, Claude-Abo „Max“, Texte im Chat. Variante B des Reiters Lokal ist nur zum Vergleich drin und wird nicht gebaut. Neu erzeugen: nicht nötig, die Datei ist die Quelle.
