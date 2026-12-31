# Entwurf

| Datei | Inhalt |
|---|---|
| `entwurf.html` | klickbarer Entwurf, im Browser öffnen |
| `template.html` | Quelle: CSS und Skript mit den Platzhaltern `/*MODELS*/` und `/*STAND*/` |
| `build.py` | setzt die Modellliste in die Quelle ein |

Bildschirme (URL-Parameter an `entwurf.html`):

| Parameter | Bildschirm | Phase |
|---|---|---|
| `?schirm=chat&offen=modes` | Modus-Menü mit Denkaufwand | 2 |
| `?schirm=chat&offen=models` | Modell-Menü, Cloud-Reiter | 4 |
| `?schirm=catalog` (`&variante=laedt`, `&variante=fehler`, `&variante=leer`) | Dialog „Modell wählen“ | 4 |
| `?schirm=settings` | Anbieter-Karte mit Standardmodell | 4 |
| `?schirm=mcp` (`&ansicht=form`, `&login=oauth`, `&login=token`) | MCP-Dialog | 7 |

Farben, Schrift und Abstände liefern die Tokens der App, nicht der Entwurf. Server-, Modell- und Preisangaben sind Beispiele bzw. ein Abzug der öffentlichen Venice-Liste.

Neu erzeugen: `https://api.venice.ai/api/v1/models?type=text` als `models.json` außerhalb des Repositories speichern, dann `python -I build.py <models.json> template.html entwurf.html`.
