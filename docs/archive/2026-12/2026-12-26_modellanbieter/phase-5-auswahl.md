# Phase 5 – Cloud in Sessions und Stationen wählen

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind sessions/registry.rs, db/{sessions,implementations}.rs, implementation/, src/lib/{agentChoice,sessions}.ts, src/components/ModelPicker*.tsx, SessionModelPicker, LiveModelPicker, StationModelChip, ADR 079 und 103. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Ohne Anbieter fehlt Cloud. Bei abgeschaltetem LM Studio bleibt Cloud mit konfiguriertem Anbieter nutzbar.

## Aufgaben

- [x] Migration 041 ergänzt die optionale Cloud-Wahl in Sessions und Stationen. Eine atomare Auswahl ersetzt getrennte Setter für diesen Wechsel. agent_backend_for und process_backend vergleichen Anbieter, Revision und Modell. Beim Wechsel zur lokalen Wahl Cloud-Felder löschen. Fehlende Anbieter oder entfernte Modelle verhindern den Start mit konkretem Hinweis.
- [x] AgentChoice und AgentTab erweitern. ModelPickerCloudPanel zeigt Anbieter, Host, Modell und Katalogdaten. Nur in Neue Session, Sessionmenü und Station aktivieren. Vor dem ersten Senden auf Übermittlung von Verlauf, Dateien im Kontext und Werkzeugausgaben hinweisen. Nach Start Zielanbieter fixieren, Modellwechsel beim selben Anbieter ab nächster Nachricht mit Prozessneustart und Verlauf. Kein stiller Wechsel zwischen lokal und extern.
- [x] Stationserstellung, Vererbung aus letzter Session, Wiederaufnahme und MCP-Schema für explizite cloudChoice zusammenführen. Explizite Wahl hat Vorrang, keine Überschreibung durch Modellempfehlung. Tool-Unterstützung nein deaktiviert das Modell, unbekannt zeigt eine Warnung. Verfügbarkeit unabhängig vom lokalen Server ermitteln.
- [x] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. In Migration 041 für sessions und implementation_stations jeweils cloud_provider_id und cloud_model_id als nullable TEXT ergänzen. Nur beide gesetzt oder beide leer zulassen. Cloud verlangt standalone. Alte Datensätze bleiben lokal. Alle SELECT-, INSERT- und UPDATE-Pfade einschließlich Duplizieren und Wiederaufnahme abgleichen. Gespeicherte IDs deaktivierter Anbieter bleiben lesbar.
2. Auflösung in einer gemeinsamen Rust-Funktion für Session und Station. Explizite Cloud-Wahl setzt standalone und beide IDs. Explizite lokale Wahl oder eine andere Betriebsart leert beide IDs. Nur eine Station ohne eigene Wahl erbt das vollständige Tupel aus der letzten Session. Keine Mischung aus eigenem Modell und geerbtem Anbieter. MCP lehnt widersprüchliche Angaben vor jeder Änderung ab. Eine Cloud-Vorgabe bleibt von automatischen Empfehlungen unberührt.
3. Vor dem Start die gesamte Auswahl unter derselben Sperre wie den Sessionstart validieren und in einer Transaktion speichern. Ab erstem Start bleibt die Kombination aus Betriebsart und Anbieter-ID einschließlich lokal fest. Bei laufendem Turn Modelländerung für die nächste Nachricht vormerken. Vor dem nächsten Versand alten Prozess mit bestehender Beendigungslogik ablösen und den Verlauf wieder aufnehmen. Kein paralleler zweiter Turn. Anbieterrevision beim Start und vor jedem Cloud-Aufruf prüfen.
4. Cloud-Tab aus der Liste aktiver Anbieter ableiten. Beim Entfernen des letzten Anbieters Tab schließen und die bisherige Auswahl als nicht verfügbar zeigen. Keine automatische Ersatzwahl. Im Modellmenü Anbieter und Host vor der Modellliste nennen. Das Speichern einer expliziten Wahl bestätigt den sichtbaren Übermittlungshinweis. Ein geerbtes Ziel auf der Stationskarte anzeigen.
5. Prüffälle für A/m und B/m mit identischen Modellnamen durchgehen. Vor Start ist A nach B möglich, danach nur A/m nach A/n. Löschen von A blockiert die Wiederaufnahme auch bei vorhandenem B/m. Explizite lokale Station nach Cloud-Session bleibt lokal. Nach Neustart bleibt eine geerbte und bereits gestartete Station an ihr ursprüngliches Ziel gebunden.

## Report-Back

- Cloud steht mit aktiven Anbietern in „Neue Session“, im Sessionmenü und auf der Stationskarte zur Wahl. Die Auswahl zeigt den Host und nennt die übermittelten Daten. Fehlende Anbieter bleiben als nicht verfügbar sichtbar. Modelle ohne Werkzeugunterstützung sind gesperrt. Unbekannte Werkzeugunterstützung wird angezeigt.
- Anbieter und Betriebsart sind nach dem Start fest. Die beim Prozessstart gespeicherte Modell-ID bleibt für den laufenden Turn gültig. Ein Modellwechsel beim selben Anbieter greift beim nächsten Senden mit einem neuen Autark-Prozess und dem vorhandenen Verlauf. Explizite Stationswahlen haben Vorrang. Beim Anlegen werden geerbtes Cloud-Ziel und Stationszuordnung zusammen gespeichert.
- Migration 041 folgt auf die bereits angewendete Migration 040 für Cloud-Kosten. Erst ein neuer Prozess übernimmt ein vorgemerktes Modell. Hilfsaufrufe der Session verwenden bis dahin das zuletzt gestartete Modell.
- Neun lokale Prüffälle mit künstlicher SQLite-Datenbank und nativem Autark-Prozess bestanden. Abgedeckt sind Altbestand, zwei Anbieter mit derselben Modell-ID, Anbieterbindung, Modellwechsel mit Wiederaufnahme, Anbieterrevision, entferntes Modell, Werkzeugfähigkeit, Stationsbindung und Anbieterlöschung. Vier Renderprüfungen deckten Reiter, Anbieterhost, Übermittlungshinweis und das geerbte oder explizite Stationsziel ab. Die Prüfung verwendete keine produktiven Daten, Schlüssel oder kostenpflichtigen Aufrufe.
- `pnpm bindings` erzeugte die IPC-Typen. `scripts/check.ps1` lief mit `exit 0` durch.
- 🟡 Die laufende Desktop-Oberfläche und die Übertragung eines echten Turns an einen Cloud-Anbieter sind ungeprüft.
