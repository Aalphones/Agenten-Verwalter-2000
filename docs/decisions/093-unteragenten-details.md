# ADR 093 — Werkzeugdetails für Unteragenten

## Kontext

ADR 042 speichert Eingabe und Ausgabe von Werkzeugaufrufen. Schritte von Unteragenten enthielten bisher Werkzeugname und Ziel.

## Entscheidung

Jeder neue Werkzeugschritt verweist mit seiner Aufrufkennung auf `tool_details`. Die Sitzung speichert bis zu 32 KiB Eingabe und 128 KiB Ausgabe. Bei Shell-Ausgaben bleibt das Ende erhalten, sonst der Anfang. Der Chat lädt gespeicherte Details beim Aufklappen. Schritte aus älteren Verläufen und reine Textmeldungen bleiben lesbar.

Claude Code und Autark ordnen Aufrufe über die Elternkennung zu. Codex ordnet den Kind-Thread anhand der Aktivitätsmeldung zu und ergänzt bei dessen Abschluss fehlende Werkzeugereignisse aus dem Thread-Verlauf. Werkzeugergebnisse des Kindes werden separat gespeichert, ohne die Werkzeugzeilen des Hauptagenten abzuschließen.

## Konsequenzen

Je Unteragenten-Aufruf kommen bis zu 160 KiB Nutzdaten zuzüglich Datenbank-Metadaten hinzu. Die Ausgabe erscheint nach dem Ergebnisereignis. Live-Ausgabe laufender Shell-Befehle bleibt eine Funktion des Hauptagenten. Eine Datenbankmigration entfällt.
