# 087 — Ein Memory-Ordner für alle Sessions eines Rechners

**Status:** angenommen · **Datum:** 2026-12-03

## Kontext

Claude Code legt die Memories einer Session unter `~\.claude\projects\<slug>\memory` ab, `<slug>` ist der Arbeitsordner. Jedes Vorhaben hat einen eigenen Arbeitsordner (`~\.verwalter\workspaces\<id>`, [ADR 011](011-vorhaben-und-sessions.md)), also auch ein eigenes Memory: was ein Agent über den Rechner oder den Nutzer lernte, starb mit dem Vorhaben und war in der nächsten Session unbekannt.

## Optionen

- **(a) Junction auf einen gemeinsamen Ordner** — gewählt. Der Verwalter legt beim Anlegen des Arbeitsordners `~\.claude\projects\<slug>\memory` als Junction auf `~\.claude\maschinen-memory` an. Claude Code liest und schreibt wie bisher, merkt den Umweg nicht, und jede Session sieht denselben Index.
- **(b) Einsammel-Skript** — verworfen: Memories erscheinen erst nach einem Lauf, Konflikte bei gleichzeitigen Sessions, ein weiterer Mechanismus, der vergessen werden kann.
- **(c) Drive-Master als gemeinsamer Ort** — verworfen: das Memory gilt für diesen Rechner (Pfade, Geräte, Anmeldungen); der Drive-Master trägt rechnerübergreifende Regeln und bleibt davon getrennt.

## Entscheidung

- Zielordner `~\.claude\maschinen-memory` liegt außerhalb von `projects\`, damit Claude Codes Aufräumen alter Projektordner ihn nicht trifft.
- `link_machine_memory` (`filesystem/workspace.rs`) läuft bei `new_session_workspace` und `stored_session_workspace`. Windows: `mklink /J` (braucht keine Adminrechte), sonst Symlink.
- Ein schon vorhandener Pfad (Ordner, Junction, Symlink) bleibt unberührt — der Verwalter schreibt nie in einen echten Memory-Ordner und zieht keinen um.
- `<slug>` = Pfad des Arbeitsordners, jedes Zeichen außer ASCII-Buchstaben und -Ziffern durch `-` ersetzt.

## Konsequenzen

- Alle Sessions dieses Rechners laden denselben Index und schreiben in dieselben Dateien; gleichzeitige Schreiber können sich überschreiben.
- Scheitert das Anlegen, meldet der Verwalter eine Zeile auf stderr und startet die Session trotzdem — sie läuft dann mit leerem Memory.
- Vorhaben, die vor dieser Änderung angelegt wurden, bekommen die Junction beim nächsten Wiederherstellen ihrer Session, sofern ihr `memory`-Ordner nicht schon existiert; vorhandene echte Ordner müssen einmalig von Hand umgezogen werden.
- Sessions ohne gespeicherten Arbeitsordner (vor Meilenstein 3) werden nicht verknüpft.
