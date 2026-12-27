# ADR 104 — Autark und Modellanbieter getrennt verwalten

**Status:** angenommen · **Datum:** 2026-12-26

## Kontext

Die Betriebsart bestimmt, wer Werkzeuge ausführt und den Verlauf führt. Autark übernimmt beides bereits selbst und verwendet bisher LM Studio für die Modellantwort. OpenAI-kompatible Modellanbieter liefern eine weitere Bezugsquelle für Modellantworten, Modelle und Tarife.

## Entscheidung

- Die Betriebsart bleibt Autark. Die Cloud-Auswahl bindet eine Session oder Station an eine Anbieter-ID und eine Modellkennung. Eine leere Cloud-Auswahl verwendet weiterhin LM Studio.
- Migration 038 speichert Anbieter, Revision und eine zufällige Referenz in SQLite. Der API-Schlüssel liegt als lokale generische Windows-Anmeldeinformation unter `Verwalter/ModelProviders/<UUID>` im Konto des angemeldeten Benutzers. Jeder Schlüssel erhält seine eigene Referenz. Die Oberfläche bekommt den Status `hasKey`. Die Schutzgrenze ist das Windows-Konto. Beliebiger Code unter demselben Konto kann auf dessen Anmeldeinformationen zugreifen. [Windows-Anmeldeinformationen](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- Eine Dateisperre serialisiert Änderungen über App-Prozesse derselben Datenbank. Die Datenbank merkt die neue Referenz vor dem Windows-Schreibzugriff vor. Eine Transaktion vergleicht die Revision, aktiviert den neuen Schlüssel und vermerkt den vorherigen für die Bereinigung. Der nächste Start bereinigt übrig gebliebene Vormerkungen. Fehler bleiben zur Wiederholung in der Liste.
- Dieselbe Basisadresse erlaubt Namens- und Schlüsselwechsel unter derselben ID. Eine neue HTTPS-Basisadresse erfordert einen neuen Schlüssel und eine neue ID. Der Wechsel und das Löschen deaktivieren die alte ID, damit historische Zuordnungen erhalten bleiben. Die nächste Reservierung muss die aktive ID in ihrer Transaktion prüfen. Bereits gestartete Abrechnung kann sich auf die historische ID stützen.
- Der gemeinsame HTTP-Client für Anbieter beschränkt Anfragen auf HTTPS und folgt keinen Weiterleitungen. Katalog, Verbindungsprüfung und Chat verwenden ihn in den Folgephasen und behandeln 3xx als Fehler. [Client-Konfiguration](https://docs.rs/ureq/3.4.2/ureq/config/struct.ConfigBuilder.html#method.max_redirects)

## Folgen

Anbieter lassen sich in den Einstellungen bearbeiten. Ein Schlüssel lässt sich nach einer Löschung oder einem Wechsel nur durch erneute Eingabe hinterlegen. Ab Migration 041 speichern Sessions und Stationen beide IDs gemeinsam. Die Session bleibt nach dem ersten Start an ihre Betriebsart und ihr lokales oder externes Ziel gebunden. Bei einem Modellwechsel innerhalb des Anbieters beginnt die nächste Nachricht mit einem neuen Autark-Prozess und dem vorhandenen Verlauf. Eine Station ohne eigene Wahl übernimmt das Cloud-Ziel der jüngsten Nicht-Stations-Session beim Start.
