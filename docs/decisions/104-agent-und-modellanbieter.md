# ADR 104 — Autark und Modellanbieter getrennt verwalten

**Status:** angenommen · **Datum:** 2026-12-26

## Kontext

Die Betriebsart bestimmt, wer Werkzeuge ausführt und den Verlauf führt. Autark übernimmt beides bereits selbst und verwendet bisher LM Studio für die Modellantwort. OpenAI-kompatible Modellanbieter liefern eine weitere Bezugsquelle für Modellantworten, Modelle und Tarife.

## Entscheidung

- Die Betriebsart bleibt Autark; seit [ADR 107](107-claude-code-mit-cloud-modell.md) gilt die Cloud-Auswahl auch für Claude Code. Die Cloud-Auswahl bindet eine Session oder Station an eine Anbieter-ID und eine Modellkennung. Eine leere Cloud-Auswahl verwendet weiterhin LM Studio.
- Migration 038 speichert Anbieter, Revision und eine zufällige Referenz in SQLite. Der API-Schlüssel liegt als lokale generische Windows-Anmeldeinformation unter `Verwalter/ModelProviders/<UUID>` im Konto des angemeldeten Benutzers. Jeder Schlüssel erhält seine eigene Referenz. Die Oberfläche bekommt den Status `hasKey`. Die Schutzgrenze ist das Windows-Konto. Beliebiger Code unter demselben Konto kann auf dessen Anmeldeinformationen zugreifen. [Windows-Anmeldeinformationen](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- Eine Dateisperre serialisiert Änderungen über App-Prozesse derselben Datenbank. Die Datenbank merkt die neue Referenz vor dem Windows-Schreibzugriff vor. Eine Transaktion vergleicht die Revision, aktiviert den neuen Schlüssel und vermerkt den vorherigen für die Bereinigung. Der nächste Start bereinigt übrig gebliebene Vormerkungen. Fehler bleiben zur Wiederholung in der Liste.
- Dieselbe Basisadresse erlaubt Namens- und Schlüsselwechsel unter derselben ID. Eine neue HTTPS-Basisadresse erfordert einen neuen Schlüssel und eine neue ID. Der Wechsel und das Löschen deaktivieren die alte ID, damit historische Zuordnungen erhalten bleiben. Die nächste Reservierung muss die aktive ID in ihrer Transaktion prüfen. Bereits gestartete Abrechnung kann sich auf die historische ID stützen.
- Der gemeinsame HTTP-Client für Anbieter beschränkt Anfragen auf HTTPS und folgt keinen Weiterleitungen. Katalog, Verbindungsprüfung und Chat verwenden ihn in den Folgephasen und behandeln 3xx als Fehler. [Client-Konfiguration](https://docs.rs/ureq/3.4.2/ureq/config/struct.ConfigBuilder.html#method.max_redirects)

## Folgen

Anbieter lassen sich in den Einstellungen bearbeiten. Ein Schlüssel lässt sich nach einer Löschung oder einem Wechsel nur durch erneute Eingabe hinterlegen. Ab Migration 041 speichern Sessions und Stationen beide IDs gemeinsam. Die Session bleibt nach dem ersten Start an ihre Betriebsart und ihr lokales oder externes Ziel gebunden. Bei einem Modellwechsel innerhalb des Anbieters beginnt die nächste Nachricht mit einem neuen Autark-Prozess und dem vorhandenen Verlauf. Eine Station ohne eigene Wahl übernimmt das Cloud-Ziel der jüngsten Nicht-Stations-Session beim Start.

In einer betroffenen Autark-Session brachen JSON-Anfragen nach rund 120 Sekunden beim Warten auf HTTP-Header ab. Zwei Streams endeten nach knapp 122 Sekunden. Der bisherige HTTP-Client begrenzte den gesamten Antwortkörper auf 120 Sekunden. Der Katalogabruf hatte eine eigene Frist von drei Sekunden. Bei aktiver Kostengrenze konnte jeder fehlgeschlagene Abruf den Versand blockieren.

Venice streamt auch bei aktiver Kostengrenze. [Venice dokumentiert](https://docs.venice.ai/guides/getting-started/openai-migration#streaming) den Kostenbeleg im letzten Datenblock vor `[DONE]`. Der Verbindungsaufbau bleibt auf zehn Sekunden begrenzt. `VERWALTER_CLOUD_RESPONSE_TIMEOUT_SECONDS` legt die Wartezeit bis zu den HTTP-Headern fest, `VERWALTER_CLOUD_READ_TIMEOUT_SECONDS` die zulässige Zeit ohne neue Daten. Die Standardwerte betragen jeweils 600 Sekunden. Die Variablen werden beim Start des Verwalters vererbt und akzeptieren positive ganze Sekunden.

Eine Dateisperre lässt über alle Autark-Prozesse derselben Installation höchstens eine aktive Modellanfrage pro Anbieter zu. Nach einem nachweislich ungesendeten Versuch oder einer bestätigten Ablehnung folgen höchstens zwei Wiederholungen mit zunehmender Wartezeit. `Retry-After` verlängert diese Wartezeit. Bei mehr als 120 Sekunden Wartezeit endet der automatische Versuch. Ein versandter Aufruf mit unklarem Ausgang hält seine Reservierung offen. Der Agent speichert eine Werkzeugrunde vor dem nächsten Cloud-Versand, damit „Mach weiter.“ am gespeicherten Ergebnis ansetzt.

Abgebrochene Antworten und HTTP 5xx werden seit [ADR 106](106-denktext-und-wiederholung.md) ebenfalls wiederholt, und der Denktext bleibt im Verlauf.

Automatische Katalogabrufe nutzen den jüngsten erfolgreichen Stand derselben Anbieterrevision bis zu 60 Sekunden. Eine Prozessgrenzen übergreifende Sperre bündelt parallele Abrufe, eine Schreibtransaktion prüft den frischen Tarifeintrag erneut vor Versand. Der Katalogabruf kann bei vorübergehenden Verbindungs- und Serverfehlern einmal wiederholt werden. Die Auswahl des Denkaufwands nutzt die vom Venice-Katalog ausgewiesene Fähigkeit und für DeepSeek V4.1 Flash 1214 Unrestricted die [dokumentierten Stufen](https://docs.venice.ai/models/deepseek-v4-1-flash-1214-unrestricted).
