# Plan: Entwürfe sparsam aus dem Design-Baukasten der Bibliothek

Ein Oberflächen-Entwurf entsteht heute teuer: Die Entwurfs-Session liest rund 45 KB Regeltext plus Galerie (90 KB) und schreibt je Entwurf rund 100 KB, davon über 70 KB Klickdummy-Skript, das jedes Mal neu entsteht (Beleg: `facepass/app/docs/design/einstellungen-entschlacken/einstellungen-entschlacken.html`, 104 KB, 824 Zeilen Skript, 291 Zeilen CSS). Der Baukasten in der Bibliothek (`_vault/design/`, Version 1.4.0) wächst nicht mit: Fehlendes landet als Zeile unter „Lücken“ und als eigenes CSS im Entwurf.

Ziel: Ein Entwurf entsteht aus Mustervorlage + gemeinsamer Mechanik + Bauteilen, die per `vault_search`/`vault_get` einzeln nachgeschlagen werden. Mechanische Regeln prüft der Verwalter. Rückmeldungen und neue Bauteile fließen als **Design-Vorschläge** zurück, die Sascha in der Bibliothek per Klick übernimmt (vorgezogener, auf Design zugeschnittener Teil von Plan D aus `docs/konzept-vault.md` §20).

Zeremonie: Vollplan (Marker: Verwalter, Bibliothek und facepass; Architektur-Entscheidung Prüf-Ansicht). Profil private: keine automatisierten Tests, Prüfkette `pnpm check` bleibt Pflicht.

## Phasen

| # | Phase | Ort | Rating | Status |
|---|---|---|---|---|
| 1 | Fehlende Bauteile: Navigation und Struktur | Bibliothek | standard | complete |
| 2 | Fehlende Bauteile: Eingabe und Daten | Bibliothek | standard | complete |
| 3 | Symbole und Klickdummy-Mechanik | Bibliothek | standard | complete |
| 4 | Mustervorlagen | Bibliothek | standard | complete |
| 5 | Prüfregeln als Seitenskript, Prüfbeispiel, Terminal-Weg | Bibliothek | standard | complete |
| 6 | Probe: Prüf-Ansicht im Verwalter (WebView2 oder Chrome) + ADR 090 | Verwalter | heikel | complete |
| 7 | Werkzeugsatz `design_`: anlegen, abgleichen, prüfen | Verwalter | heikel | complete |
| 8 | Design-Vorschläge: Speicher, Werkzeug, Übernahme | Verwalter | heikel | complete |
| 8b | Lebende Beispiele, Bauteile und Ordner im Baum | Verwalter, Bibliothek | standard | complete |
| 9 | Design-Vorschläge: Ansicht in der Bibliothek | Verwalter | standard | complete |
| 10 | Regeln umstellen: Nutzer-Ebene und facepass | Skills, facepass | standard | complete |
| 11 | Probe-Entwurf mit Verbrauchsbeleg | facepass | standard | complete |

Alle Phasen laufen nacheinander: Die Bibliothek hat keine Versionsverwaltung und keine Arbeitsbäume; Phasen 1–5 schreiben dieselben Index- und Versionszeilen, 7–9 bauen aufeinander auf. Phasen 1–5 schreiben direkt in die Bibliothek — die Freigabe dieses Plans ist die Prüfung; jede dieser Phasen zippt vorher `_vault/design/` in ihr Scratchpad.

## Kontrakt

### Bibliothek `_vault/design/`

- `baukasten/` — wie heute, dazu `symbole.js` (P3), `kit/dummy.js` (P3), `kit/sprungleiste.js` (P1), `kit/pruefung.js` (P5).
- **Kopiersatz** (was in Projekte und Entwürfe kopiert wird): alles unter `baukasten/` außer `galerie.html`, `galerie/`, `preview.png`, `manifest.yaml`, `kit/pruefung.js`.
- `muster/<name>/` — `<name>.html`, `manifest.yaml` (`kind: design`, `entrypoint: <name>.html`, `tags`), Mustervorlage bindet `_baukasten/…` relativ ein (P4).
- `werkzeuge/pruefe.py` — Terminal-Weg der Prüfung (P5); `testfaelle/schlecht.html` — Prüfbeispiel.
- `CHANGELOG.md` — je Änderung eine Zeile unter der Version; Versionskopf in `tokens.css` und `kit.css` ist die Version des Baukastens.

### Seitenschnittstelle `ui.dummy` (P3, `kit/dummy.js`, höchstens 250 Zeilen, ohne Abhängigkeit)

| Aufruf | Wirkung |
|---|---|
| `ui.dummy.routen({name: (param) => html}, {start, ziel})` | Adresse `#/name/param`; zeichnet `ziel` (Selektor, Vorgabe `main`) neu; Scrollstand je Route |
| `ui.dummy.zustand()` | liest `?variante= &thema=hell\|dunkel &dichte=compact\|touch &dialog=<id> &blatt=<id> &scroll=<id>`, setzt `data-variante` am `body`, `data-theme`/`data-density` an `html`, öffnet Dialog bzw. Blatt, scrollt; gibt die Werte als Objekt zurück |
| `ui.dummy.varianten([{wert, name}])` | Umschalter in der Entwurfsleiste der Vorlage, schreibt `?variante=` |
| `ui.dummy.dialog({titel, inhalt, knoepfe:[{text, rolle, aktion}]})` | `<dialog>` nach Katalog-Aufbau, öffnet ihn, gibt das Element zurück |
| `ui.dummy.zeilen(daten)` | HTML der Einstellungszeilen; Typen `sw` (Schalter), `num` (Zahl mit Einheit), `swnum`, `swtime` (Schalter mit Zahl/Uhrzeit), `seg` (Segment), `sel` (Auswahl), `val` (Anzeige), `btn` (Knopf); Felder je Typ wie in `einstellungen-entschlacken.html` Zeile 422–427 |
| `ui.dummy.tabelle({spalten, zeilen, auswahl, sortierbar})` | Tabelle nach Katalog „Tabelle“ |
| `ui.dummy.schritte(namen, {ziel})` | Weiterschalten zwischen Bildschirmen (Kiosk), Pfeiltasten und Klick |
| `ui.dummy.esc(text)`, `ui.dummy.merke(schluessel, wert?)` | HTML-Escape; Browser-Speicher mit try/catch |
| `ui.sym(name, groesse = 16)` (`symbole.js`) | `<svg class="sym" width height aria-hidden="true"><use href="#ui-s-<name>"/></svg>`; das Sprite wird beim Laden in die Seite eingefügt (externe SVG-Verweise sind unter `file://` gesperrt) |

Klasse `beispiel` kennzeichnet erfundene Werte.

### Prüfergebnis (P5, `kit/pruefung.js`)

Das Skript prüft die geladene Seite und legt `window.__uiPruefung = {regeln: <Version>, befunde: [{regel, satz, selektor, wert}], menge: {css, skript}}` an; existiert im Elternfenster `#ui-pruefbericht`, hängt es dort eine Zeile JSON an. Optionen über `window.__uiPruefRegeln` (Inhalt einer `pruefregeln.json`):

```json
{ "breiten": [390, 860, 1366, 1440], "hoehe": 900, "themen": ["hell", "dunkel"],
  "ausnahmen": [{ "regel": 5, "selektor": ".glas" }], "grenzen": { "css": 60, "skript": 150 } }
```

### Werkzeugsatz `design_` (P7, P8; angeboten wie `vault_`: nur bei eingeschalteter Bibliothek mit Ordner)

| Werkzeug | Eingaben | Ergebnis |
|---|---|---|
| `design_create` | `ziel` (Ordner relativ zu einem Repository des Vorhabens, oder `artefakte/<name>`), `muster` (optional: Name unter `_vault/design/muster/` oder Repo-Pfad eines Musters), `theme` (optional: Repo-Pfad einer `theme.css`), `projekt` (optional: Repo-Pfad des Projekt-Bauteilordners, z. B. `docs/_design/gymid`) | legt `<ziel>/<name>.html` (Muster bzw. `vorlage.html`) und `<ziel>/_baukasten/` (Kopiersatz, bei `projekt` dessen `*.css` und `*.js` unter `_baukasten/projekt/`, dann `theme.css`) an; die Seite bindet Stile in der Reihenfolge `tokens.css`, `kit.css`, `projekt/*.css`, `theme.css` ein; lehnt ab, wenn `ziel` existiert und nicht leer ist; Liste der angelegten Dateien |
| `design_sync` | `ziel` (Repo-Pfad eines Projekt-Designordners, z. B. `docs/_design`), `nur_vergleich` (bool) | kopiert den Kopiersatz nach `<ziel>/baukasten/` und jedes Muster der Bibliothek nach `<ziel>/muster/<name>/`, setzt unter die erste Kopfzeile jeder Textdatei „Projektkopie — Quelle: Design-Baukasten der Bibliothek <Version>; Änderungen dort, Abgleich mit design_sync“; `nur_vergleich` meldet je abweichender Datei eine Zeile (Stempelzeile ignoriert) oder „keine Abweichung“ |
| `design_check` | `datei` (Repo-Pfad oder `artefakte/…`), `regeln` (optional: Repo-Pfad einer `pruefregeln.json`), `adresse` (optional, z. B. `?variante=leer`), `bilder` (bool) | je Befund eine Zeile `R<regel> <breite> <thema> <selektor> — <satz>`, höchstens 40 plus Anzahl der übrigen, dazu Menge CSS/Skript; mit `bilder` je Breite und Thema ein PNG im Scratchpad der Session, Pfade im Ergebnis |
| `design_propose` | `art` (`bauteil`, `regel`, `muster`, `grundsatz`), `titel`, `begruendung`, `operationen: [{pfad, art: neu\|ersetzen\|anhaengen, alt?, text}]` (Pfade relativ zu `_vault/design/`), `vorschau` (optional: Pfad, der in der Vorschau geöffnet wird) | speichert den Vorschlag, prüft sofort jede Operation gegen den heutigen Stand; Kennung und Prüfergebnis |

Schreibgrenze aller Werkzeuge: nur in Repositories des Vorhabens der Session und in dessen Artefakte-Ordner; `design_propose` schreibt nichts in die Bibliothek.

**Auslöser für Vorschläge — eine Quelle (P8):** Der MCP-Zugang liefert in der Antwort auf `initialize` ein Feld `instructions`, zusammengesetzt aus den angebotenen Werkzeugsätzen (neue Trait-Methode `ToolSet::instructions() -> Option<&'static str>`, Vorgabe `None`). Claude Code zeigt diesen Text jeder Session im Systemprompt, auch wenn die Werkzeuge selbst verzögert geladen werden. Text von `DesignTools` (wörtlich, höchstens 600 Zeichen):

> Design-Baukasten: Schlage mit design_propose vor, statt lokal nachzubauen, wenn (1) beim Entwerfen oder Umsetzen einer Oberfläche ein allgemein brauchbares Bauteil fehlt oder nicht taugt, (2) eine Rückmeldung des Benutzers zu einer Oberfläche allgemein gilt — auch ein Kommentar an einem Entwurf im Reiter „Artefakte“ —, (3) ein freigegebener Entwurf einen neuen Bildschirmtyp zeigt, (4) design_sync eine Abweichung in einer Projektkopie meldet. Projektbezogenes gehört ins Projekt. Ablauf und Zielorte: vault_get _vault/design/README.md, Abschnitt „Rückfluss“.

Dieselben vier Auslöser stehen in der Beschreibung von `design_propose`.

### Design-Vorschläge (P8, P9)

Tabelle `design_candidates` (Migration 031): `id`, `project_id`, `session_id`, `created_at`, `kind`, `title`, `reason`, `operations_json`, `preview_path`, `status` (`offen`, `uebernommen`, `verworfen`, `zurueckgenommen`), `before_json` (Inhalt jeder berührten Datei vor der Übernahme), `result_text`, `decided_at`.

Übernahme: alle Operationen prüfen (`neu`: Datei fehlt; `ersetzen`: `alt` steht genau einmal in der Datei; `anhaengen`: Datei existiert), erst dann schreiben, je Datei über `vault::edit::write_text`. Berührt sie `baukasten/kit/` oder `baukasten/galerie/`, läuft danach `python _vault/design/werkzeuge/index.py` (60 s Zeitlimit); Ergebnis als `result_text`. Rücknahme stellt `before_json` wieder her, solange keine berührte Datei seitdem geändert wurde.

Vorschau: Artefakt-Server, Weg `…/<bibliothek-token>/vorschlag/<id>/<pfad>` liefert die Datei mit angewandten Operationen (simuliert im Speicher), sonst die Datei der Bibliothek; `<pfad>` ist der volle bibliotheksrelative Pfad (z. B. `_vault/design/baukasten/galerie/eingabe.html`), damit relative Links der Seite im Weg bleiben. `vorschau` in `design_propose` ist ebenfalls ein Pfad relativ zu `_vault/design/`. Die Adresse liefert der Tauri-Befehl `design_candidate_preview_url(id)` (sechster Befehl neben list, get, apply, reject, revert).

### Rückfluss-Tabelle (P10 schreibt sie einmal als Abschnitt „Rückfluss“ in `_vault/design/README.md`; Skills verweisen nur darauf)

| Was entsteht | Weg |
|---|---|
| Bauteil fehlt oder taugt nicht, allgemein gültig | `design_propose` art `bauteil`: Stil in `kit/<gruppe>.css`, Abschnitt in `bauteile/<gruppe>.md`, Beispiel in `galerie/<gruppe>.html`, Zeile in `CHANGELOG.md` |
| Rückmeldung, die sich mechanisch prüfen lässt | `design_propose` art `regel`: neue Regel in `kit/pruefung.js` + Zeile im Prüfbeispiel |
| Rückmeldung, die nur mit Urteil prüfbar ist, allgemein | Do/Don't-Liste von `mode-design` (Nutzer-Ebene, direkt) |
| Bauteil, das nur ein Projekt braucht | Projekt-Bauteilordner im Repository (bei facepass `docs/_design/gymid/`), normaler Commit, kein Vorschlag |
| Rückmeldung zu einem Projekt (Optik, Plattform) | Regeln, Theme und Grundsätze des Projekts (bei facepass `docs/_design/`) |
| freigegebener Entwurf eines neuen Bildschirmtyps | `design_propose` art `muster` |
| Änderung an einer Projektkopie (Kolleginnen und Kollegen ohne Bibliothek) | `design_sync nur_vergleich` zu Beginn jeder Entwurfs-Session; Abweichung → Vorschlag |

## Finale Abnahme

- Pflichtlektüre von `mode-design` und `project-design` vor dem ersten Bildschirm je höchstens 20 KB (`wc -c` der genannten Dateien); kein Skill verweist auf das Lesen einer Galerie oder von `kit/*.css`.
- Ein neuer Entwurf aus einer Mustervorlage hat höchstens 60 Zeilen eigenes CSS und 150 Zeilen eigenes Skript (P11).
- `design_check` meldet für `testfaelle/schlecht.html` jede Regel; für die vier Muster und die beiden facepass-Beispiele nichts.
- Ein Design-Vorschlag lässt sich in der Bibliothek gerendert ansehen, übernehmen und zurücknehmen; nach der Übernahme ist der Index neu erzeugt.
- Die Vorschau eines Bauteil-Katalogs zeigt jedes Bauteil lebend über seinem Code, hell und dunkel umschaltbar.
- facepass `docs/_design/baukasten/` ist Projektkopie der aktuellen Bibliotheksversion, `design_sync nur_vergleich` meldet „keine Abweichung“.
- P11 hält den Verbrauchsbeleg eines Probe-Entwurfs mit Lese- und Ausgabemengen fest.

## Von mir gesetzt

- facepass behält eine Projektkopie, weil Kolleginnen und Kollegen keine Bibliothek haben; Quelle ist die Bibliothek, Abgleich per `design_sync`.
- facepass hat zwei Ebenen (Saschas Entscheidung 07.12.): `baukasten/` ist reine Kopie der Bibliothek, GymID-eigene Bauteile stehen in `docs/_design/gymid/` darüber (im Git, für alle im Team sichtbar). Heute ist `baukasten/` eine selbst gepflegte GymID-Fassung von 1.2.0 mit Zusätzen; Phase 10 löst die Zusätze vor dem ersten Abgleich heraus.
- Muster Einstellungen, Liste mit Detail, Dashboard liegen allgemein in der Bibliothek; Kiosk-Ablauf nur bei facepass (`docs/_design/muster/kiosk-ablauf/`).
- Bauteil nachschlagen baut nichts Neues: `vault_search` + `vault_get` mit `line` liefert einen Katalog-Abschnitt vollständig (geprüft 07.12. mit „Schalter“).
- Prüfregeln stehen einmal, als Seitenskript; Verwalter und Terminal-Skript sind nur Läufer.
- Terminal-Weg prüft mit Chrome headless (`--dump-dom`, Rahmenseite mit iframes; am 07.12. auf diesem Rechner belegt: 390 px Breite und Überbreite 608 px korrekt zurückgemeldet), Edge nur als Ersatz.
- Rücknahme einer Übernahme statt Papierkorb, weil `write_text` ersetzt und nicht löscht.
- facepass-Anteil ohne Ticket-Nummer (Saschas Entscheidung 07.12.).
- Wann vorgeschlagen wird, steht einmal: in den Server-Anweisungen des MCP-Zugangs und in der Beschreibung von `design_propose`; die Rückfluss-Tabelle einmal in der Bibliotheks-README (Saschas Entscheidung 07.12.). Server-Anweisungen statt nur Werkzeugbeschreibung, weil Claude Code MCP-Werkzeuge verzögert lädt und die Beschreibung sonst erst nach einem ToolSearch sichtbar wäre. Damit greifen die Auslöser auch beim Umsetzen und bei Artefakt-Kommentaren, ohne dass Umsetzungs-Skills eine Zeile brauchen.
- Draußen: alte Entwürfe auf den neuen Baukasten heben; Kiosk-Lücken (Wortmarke, Gesichts-Symbol, Partner-Logos); übriger Plan D (Wissenskandidaten aus Retros).

## Konfidenz

- 🟡 Rendert eine versteckte WebView2 im Verwalter bei 390 px und liefert Bilder? → Phase 6 prüft genau das und entscheidet; Chrome-Weg ist belegt und bleibt Ersatz.
- 🟡 Reicht `ui.dummy` für Kiosk-Abläufe? → am Kiosk-Muster in Phase 10 prüfen; Fehlendes als Design-Vorschlag.
- Fehlerklassen geprüft: TypeScript (`fetch` wirft nicht bei Fehlerstatus) → P9, wo die Ansicht Vorschau-Adressen lädt; React, Python: keine einschlägig; Rust, Tauri: keine Einträge.

## Summary

Plan abgeschlossen (Phasen 1–11): Bibliothek 1.9.0 mit Bauteilen, `ui.dummy`, vier Mustern und 17 Prüfregeln; Verwalter mit `design_`-Werkzeugen, Design-Vorschlägen und Ansicht; Regeln und facepass umgestellt.

**Verbrauchsbeleg Probe-Entwurf „Nachprüfung Bündel“ (Phase 11, Sonnet 5.5, Muster Liste mit Detail):**

| | Ausgangszahlen (Plan-Anfang) | Probe |
|---|---|---|
| Regeltext vor dem ersten Bildschirm | rund 45 KB plus Galerie 90 KB | 18,1 KB Pflichtlektüre (project-design 7,2 · Grundsätze 4,9 · Verwaltung-Regeln 6,0); zusätzlich mode-design 5,9 KB (Vorrang von project-design nicht beachtet) und Bauteil-Abbildung 8,2 KB; Galerie und `kit/*.css` nicht gelesen |
| Gelesen bis zum ersten Schreiben (Dateien und `vault_search`) | über 135 KB | rund 26 KB Regeln und Aufgabe, dazu Station-Skript 16,6 KB |
| Entwurfsgröße | 104 KB (Einstellungen) bzw. 39,9 KB (altes Bündel) | 11,2 KB eigene Seite (`_baukasten/` 170 KB ist Kopie, nicht geschrieben) |
| Eigenes CSS / Skript | 291 / 824 Zeilen | 31 / 66 Zeilen (Grenzen 60 / 150) |
| `design_check`-Ersatz `pruefe.py` | — | 0 Befunde, 17 Regeln, 4 Breiten × 2 Themen |
| Kosten der ganzen Session | — | rund 0,9 $ (Beleg: 0,81 $ bei 23 Aufrufen, Kontext Start 64k, Spitze 126k, davon Grundlast 44k) |

Grenzen des Belegs: Die `design_*`-Werkzeuge fehlten in dieser Session; Ordner und Prüfung liefen von Hand (Kopie der Projektkopie, `pruefe.py`). Das Bildurteil des `entwurfspruefer` lautete „nicht bestanden“; behoben: Knöpfe unter 859 px untereinander mit 44 px Höhe, Ablehnen-Beschriftung mit Zahl. Offen: Aufnahmen nur als kleine Kacheln ohne Vergleichsansicht und ohne Zeit je Aufnahme, Warn- und Infokasten, 390-px-Foto zeigt Überlauf (🟡 möglich Artefakt von Chromes Mindestbreite im Kopflosmodus; `pruefe.py` meldet bei 390 px keine Überbreite).

## Files touched

Verwalter-Repo: Plan-Ordner. facepass (nicht committet, Sascha entscheidet): `app/docs/design/nachpruefung-buendel-probe/`.

## Commits

Siehe Git-Verlauf der Phasen 1–11 (letzter: Phase 11 und Archivierung).

## Deviations from plan

- Phase 11 ohne `design_create`, `design_check`, `design_propose` (in der Session nicht angeboten); kein Bauteil fehlte, daher kein Vorschlag nötig. Abnahmekriterium „je höchstens 20 KB Pflichtlektüre“ gilt für project-design plus Grundsätze plus Regeln (18,1 KB); mode-design kam zusätzlich.

## Follow-ups

- Prüfen, warum `design_*` in Stationen des Vorhabens nicht erscheinen (Bibliothek-Schalter oder alte App-Fassung) und die Probe damit wiederholen.
- Probe-Ordner ansehen und löschen oder übernehmen (Sascha).
