# Artefakte: Speicheranzeige

## Entwurf

| Datei | Bildschirme | Phase |
|---|---|---|
| `entwurf/entwurf-speicheranzeige.html` | Seitenleiste mit Kachel-Leiste (Kontingent-Tacho, RAM-Riegel, Session-Zahl); Speicher-Fenster (Wer belegt, Wo es liegt, Sessions mit Beenden und Rückfrage, Waise, andere Programme); Warnleiste; Einstellungen → App → Speicher; Sessions-Fenster (Kennzahlen, Prognose nach Vorhaben, Sortierung, Vorhaben-Karten mit aktiven und beendeten Sessions) | 4, 5, 6 |

- **Ansehen:** Datei im Browser öffnen, sie ist eigenständig (kein Netz nötig). Die dunkle Leiste oben gehört nicht zur App: Zustand des Speichers, Kontingent (Tacho/Sanduhr, „+15 %“, Reset), Tempo, Sessions an/aus, Ansicht (Session/Einstellungen), Breite (860, 1366, Voll), Thema, ⓘ Aufgabe. Gewählt ist der Tacho; die Sanduhr war die verworfene Alternative.
- **Startzustand per Adresse:** `state=ok|caution|critical|off|error` (Speicherstufe; `off` = Schalter aus, `error` = keine Messung), `pop=1` (Speicher-Fenster offen), `confirm=<pid>` (Rückfrage beim Beenden), `memhot=<Vorhaben>` (Vorhaben im Balken hervorgehoben), `sess=1` (Session-Kachel an), `spop=1` (Sessions-Fenster offen), `sort=mb|usd|rate|ctx`, `open=<Vorhaben>` (Karte aufgeklappt), `tempo=calm|normal|hot` (Prognose), `q=<Prozent>` (Kontingent), `quota=gauge|glass`, `theme=dark`, `w=860|1366`, `scroll=<px>` (offenes Fenster scrollen), `#/einstellungen`.
- **Werte:** Farben, Schrift, Radien und Abstände sind die Tokens aus `src/styles/theme.css` (Stand 2026-12-02), als Hex-Werte eingesetzt; neu sind nur die Gruppenfarben `--p1` … `--p9` und `--own-app`, `--own-rest` (Phase 5 legt sie als `--color-group-*` und `--color-memory-*` an).
- **Daten:** Speicher je Prozess (Größen der Claude-Prozesse samt Hilfsprozessen, Verwalter-Fenster, fremde Programme) und der Stand „Normal“ (24,5 von 29,7 GB) sind am 2026-12-02 gegen 11:45 auf dem Rechner des Benutzers gemessen. Beispiele (nicht gemessen): Namen der Sessions und Vorhaben, Zustände Gelb und Rot, Kontingent-Stand, Tempo, Kosten, Kontingent-Anteile, Kontext, Modelle, Laufzeiten und die beendeten Sessions.
- **Neu erzeugen:** von Hand gepflegte Einzeldatei, kein Generator. Prüfbilder entstanden headless mit Edge (`msedge --headless --screenshot --window-size=… <datei>?<parameter>`), je hell und dunkel bei 860, 1366 und voller Breite.
- **Bauteile im Design-Vault:** Tacho, RAM-Riegel, gestapelter Balken, Objekt-Karte mit Messwerten und Zebra-Liste mit Gruppenlinie stehen seit 2026-12-02 im Baukasten (Gruppe „Daten“, Fassung 1.4.0) — Aufbau und Do/Don't dort, Werte aus dem Theme dieses Projekts.
