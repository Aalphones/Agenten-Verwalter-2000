# Phase 1 – Anbieter und Schlüssel verwalten

## Kontext

README.md, AGENTS.md und docs/conventions/{rust,typescript,react,tailwind,linting}.md lesen. Rust-Pfade ab src-tauri/src/. Relevante Stellen sind settings/mod.rs, commands/settings.rs, db/migrations.rs, src/features/settings/{settingsCatalog.ts,SettingsView.tsx}. Fehlerklassen waren bei der Planung nicht zugänglich.

## Akzeptanzkriterien

Nach einem Neustart sind mehrere Anbieter bearbeitbar. Nur der Status des Schlüssels ist lesbar.

## Aufgaben

- [ ] Migration 038 in db/migrations registrieren. model_providers(id, name, base_url, credential_ref, revision, deleted_at), eindeutige aktive Namen. Historische IDs erhalten. In providers/credentials.rs Windows Credential Manager pro Benutzer mit zufälliger Referenz verwenden. Schlüsselwechsel erst neu speichern, dann DB umschalten, alte Referenz entfernen. Fehler und verwaiste Einträge bereinigen. Keine Klartextalternative.
- [ ] commands/providers.rs registrieren. Nur absolute HTTPS-Basis ohne Zugangsdaten, Query oder Fragment akzeptieren, Schluss-Slash entfernen, Weiterleitungen sperren. Neue Adresse verlangt neuen Schlüssel und neue Anbieter-ID, damit gespeicherte Sessions ihr Ziel behalten. Löschen sperrt neue Aufrufe sofort, laufende Abrechnung erhalten.
- [ ] ModelProvidersRow in der Einstellungssuche registrieren. Liste mit Hinzufügen, Bearbeiten, Schlüssel ersetzen und Löschen. Venice-Vorlage setzt https://api.venice.ai/api/v1. Passwortfeld nach Übergabe leeren. Fehlertexte, IPC-Diagnosen und Logs auf Schlüssel prüfen. ADR 104 zur Trennung von Agent und Anbieter anlegen.
- [ ] Bei geänderten IPC-Typen pnpm bindings ausführen. Code-Map, Glossar und betroffene Konventionen aktualisieren. Prüfkette nach AGENTS.md ausführen.

## Ablauf und Prüffälle

1. Migration 038 über db/migrations.rs anhängen. provider_id als UUID, revision ab 1. Neue Schlüssel unter Verwalter/ModelProviders/<UUID> als generische Windows-Anmeldeinformation des angemeldeten Benutzers speichern. Dienste und andere Windows-Benutzer erhalten keine Kopie. Nur Rust liest den Wert. Rückgabe an die UI ausschließlich hasKey. Keine Debug-Ausgabe für Eingabe oder HTTP-Header. Schutzgrenze ist das Windows-Konto, kein Schutz vor beliebigem Code unter demselben Konto.
2. providers_save und providers_delete erhalten bei bestehenden Einträgen expectedRevision. Schreibvorgänge im Core serialisieren. Neue Referenz vor dem Windows-Schreibzugriff in einer SQLite-Aufräumliste vormerken. Anschließend in einer kurzen Transaktion die Revision vergleichen, neue Referenz aktivieren, deren Vormerkung entfernen und die alte Referenz zur Löschung vormerken. Erst nach Commit alte Anmeldeinformation löschen. Bei Konflikt bleibt der alte Zustand erhalten. Aufräumliste beim Start vor Änderungen abarbeiten, nur unreferenzierte Einträge im eigenen Namensraum löschen. Bereits fehlend gilt als erledigt. Fehler sichtbar lassen.
3. Ohne newKey bei unveränderter URL bleibt der Schlüssel bestehen. Leere Eingabe ersetzt keinen Schlüssel. Adresswechsel erzeugt in derselben Transaktion einen neuen Anbieter und deaktiviert die alte ID. Löschung setzt deleted_at, leert credential_ref und erhöht revision. Die nächste Reservierung prüft den aktiven Datensatz erneut.
4. Prüffälle mit fiktivem Schlüssel in isoliertem Profil durchgehen. Zwei Editoren öffnen Revision 1. Nach Speichern in A darf B weder Schlüssel noch Namen überschreiben. Windows-Schreibfehler lässt Revision 1 aktiv. Absturz nach erfolgreichem DB-Wechsel lässt nur die alte Referenz zur Bereinigung zurück. In den Rückgaben, SQLite und Fehlermeldungen darf der Testwert nie auftauchen.

## Report-Back
