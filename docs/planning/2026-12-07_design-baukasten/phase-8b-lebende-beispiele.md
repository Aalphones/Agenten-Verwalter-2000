# Phase 8b — Lebende Beispiele, Bauteile und Ordner im Baum

Die Vorschau einer Markdown-Datei der Bibliothek zeigt heute `html`-Blöcke nur als Code (Bild von Sascha 07.12.: `bauteile/eingabe.md`). Künftig steht über jedem `html`-Block das gerenderte Bauteil mit den Stilen des Baukastens.

## Kontext

- `src/features/vault/LibraryMarkdownPreview.tsx` (25 Zeilen: entfernt den YAML-Kopf, rendert über `@/components/Markdown`), `src/features/vault/LibraryPreviewFrame.tsx` (Rahmen mit `sandbox="allow-scripts"`, Adresse über `vaultPreviewUrl`), `src/components/Markdown` (Code-Blöcke mit Sprache und „Kopieren“)
- `src-tauri/src/artifacts/server.rs` (`answer_library` Zeile 310, Kopf Zeile 1–16: Token, CSP), Vorschlags-Weg aus Phase 8 als Muster für einen erzeugten Weg
- `src-tauri/src/vault/extract.rs` (Abschnitte, Metadaten), `src-tauri/src/vault/meta.rs`
- `docs/conventions/react.md`, `typescript.md`, `tailwind.md`; Fehlerklasse TypeScript: `fetch` wirft nicht bei Fehlerstatus

## Auftrag

1. **Kopf-Schlüssel `beispiel`:** Eine Markdown-Datei der Bibliothek darf im YAML-Kopf `beispiel: <Ordner relativ zur Datei>` tragen; der Ordner enthält `tokens.css`, `kit.css` und optional `kit.js`, `symbole.js`, `kit/dummy.js`. Die sechs Kataloge `_vault/design/bauteile/*.md` bekommen `beispiel: ../baukasten`.
2. **Erzeugter Weg im Artefakt-Server:** `…/<bibliothek-token>/beispiel/<md-pfad>?block=<n>&thema=hell|dunkel[&vorschlag=<id>]` — liest die Datei (mit `vorschlag` in der Fassung mit angewandten Operationen aus Phase 8), nimmt den n-ten `html`-Block (Zählung ab 0), liest `beispiel` aus dem Kopf und liefert eine Seite: `<html data-theme="light|dark">`, `<link>` auf `tokens.css` und `kit.css` über den vorhandenen Weg `bibliothek/<ordner>/…`, `<body class="ui">` mit 16 px Innenabstand, darin der Block unverändert, danach die vorhandenen Skripte des Ordners, zuletzt ein kleines Skript, das die Inhaltshöhe per `postMessage({type: 'ui-beispiel-hoehe', hoehe})` an das Elternfenster meldet (bei Laden und per `ResizeObserver`). Ohne `beispiel` im Kopf oder ohne n-ten Block: 404. Gleiche CSP wie `bibliothek/`.
3. **Befehl** `vault_example_url(path, block, theme, candidate?) -> String` in `src-tauri/src/commands/vault.rs`, Wrapper in `src/lib/vault.ts`; `pnpm bindings`.
4. **Oberfläche:** `src/components/Markdown` bekommt eine optionale Eigenschaft `renderBlock?: (sprache: string, code: string, index: number) => ReactElement | null`, die vor dem Code-Block eingefügt wird (Index zählt nur Blöcke dieser Sprache). `LibraryMarkdownPreview` liest `beispiel` aus dem Kopf; ist er gesetzt, rendert es für `html`-Blöcke `LibraryExampleFrame` (neu, `src/features/vault/LibraryExampleFrame.tsx` + `.css`): Rahmen mit `sandbox="allow-scripts"`, Höhe aus der Nachricht (nur von der eigenen Server-Herkunft angenommen, höchstens 1200 px, Startwert 120 px), Umschalter „Hell | Dunkel“ je Beispiel (Vorgabe: Thema der App), Linie zum Code darunter. Weicht der ungespeicherte Text vom gespeicherten ab, steht über dem Beispiel „zeigt den gespeicherten Stand“.
5. Für Phase 9: `LibraryExampleFrame` nimmt optional `candidate`, damit die Vorschlags-Ansicht Katalog-Abschnitte eines Vorschlags lebend zeigt.
6. **Ordner im Baum:** `pushSubgroups` in `src/features/vault/libraryRows.ts` (Zeile 262) hängt heute alle Einträge einer Untergruppe flach nach Titel ein; dadurch stehen `werkzeuge/*.py` und `wissen/*.md` zwischen den Katalogen. Künftig bilden Einträge, deren Pfad unterhalb der Untergruppe in einem Ordner liegt, eine Ordner-Zeile (`kind: 'folder'`, Schlüssel über `folderKey`, aufklappbar, Zahl der Einträge); Einträge direkt in der Untergruppe bleiben oben. `revealKeysOf` öffnet diese Ordner mit. Gilt für alle Untergruppen, nicht nur `design`.
7. **Bauteile als Einträge im Baum:** Eine Markdown-Datei mit `beispiel` im Kopf bekommt im Baum einen Aufklapp-Pfeil; darunter steht je `## `-Überschrift eine Zeile (neue Zeilenart `kind: 'section'` mit Pfad, Zeile, Titel). Die Abschnitte liefert das Backend aus `vault/extract.rs` (`markdown_sections`): `VaultTreeFile` bekommt `sections: Vec<{ line, title }>`, nur für Dateien mit `beispiel`, nur Ebene 2. Ein Klick öffnet die Datei in der Vorschau und rollt zum Abschnitt; der Filter im Baum findet auch Abschnitts-Titel. `pnpm bindings`.
8. `docs/code-map.md` (Zeile „Bibliothek“), `docs/konzept-vault.md` §6 (Satz: Kataloge mit `beispiel` zeigen ihre Bauteile lebend und je Bauteil als Eintrag im Baum).

## AK

- `bauteile/eingabe.md` in der Vorschau: über jedem `html`-Block steht das gerenderte Bauteil (Textfeld mit Fehlerzustand, Schalter mit Zustandssatz …), Höhe passt ohne inneren Rollbalken, Umschalter wechselt hell/dunkel.
- Eine Markdown-Datei ohne `beispiel` sieht unverändert aus.
- Unter „design“ stehen im Baum die Ordner `bauteile`, `werkzeuge`, `wissen` und der UI-Baukasten; keine `.py`-Datei steht mehr zwischen den Katalogen.
- „Bauteile: Eingabe“ klappt auf und zeigt „Schalter“ als eigene Zeile; Klick rollt die Vorschau zum Schalter mit lebendem Beispiel; Filter „Schalter“ zeigt die Zeile.
- Ein Skript im Beispiel kann weder Befehle der App aufrufen noch die Oberfläche verlassen (Sandbox ohne `allow-same-origin`; geprüft mit einem Block, der `window.parent.document` liest → Fehler in der Konsole des Rahmens).
- `pnpm check` grün; in `pnpm tauri dev` an allen sechs Katalogen angesehen.

## Report-Back

Status: complete. `pnpm check` grün (Typen, Lint, Format, Build, `cargo fmt`, Clippy). Nicht in `pnpm tauri dev` angesehen: die Sichtprüfung der sechs Kataloge steht aus.

- Backend: Kopf-Schlüssel `beispiel` (`meta.rs`), Abschnitte und Code-Blöcke (`extract.rs`), `VaultTreeFile.sections` (nur für Dateien mit `beispiel`), Weg `beispiel/` mit Höhen-Skript, Befehl `vault_example_url`.
- Oberfläche: `renderBlock` in `Markdown`, `LibraryExampleFrame` (Hell/Dunkel, optional `candidate` für Phase 9), `LibraryMarkdownPreview` (Hinweis „gespeicherter Stand“, Rollen zur Überschrift), Ordner und Abschnitts-Zeilen im Baum, Filter über Abschnitts-Titel.
- Bibliothek: die sechs Kataloge tragen `beispiel: ../baukasten`; Sicherung vorher als `design-vor-8b.zip` im Scratchpad.
- Abweichung: Die Höhen-Nachricht wird nicht über die Herkunft geprüft (in der Sandbox ist sie `"null"`), sondern über `event.source === iframe.contentWindow`.
- Abweichung: Der YAML-Kopf wird in der Vorschau durch gleich viele Leerzeilen ersetzt statt entfernt, damit Überschrifts-Zeilen denen der Datei entsprechen.
