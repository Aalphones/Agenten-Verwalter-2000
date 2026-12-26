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

## Report-Back
