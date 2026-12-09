# 088 — Review-Bericht für Dateien außerhalb der Repositorys

**Kontext:** `report_note` lehnte Dateien im Plan-Ordner des Vorhabens ab, und die Fertigmeldung verlangte trotzdem eine Erklärung; Stationen, die nur dort schrieben, liefen in wiederholte Fehlaufrufe. Bereiche über 80 Zeilen in `at` scheiterten ebenfalls.

**Optionen:** Plan-Ordner annehmen · Nachfrage abschalten, wenn nichts in einem Repository liegt · beides.

**Entscheidung:** Beides. `docs/planning` im Arbeitsordner des Vorhabens ist ein gültiger Ort ohne `repository_key`. Die Fertigmeldung fragt nur nach, wenn eine geschriebene Datei als Ort annehmbar ist. Ein längerer Bereich in `at` endet nach 80 Zeilen.

**Konsequenzen:** Eine Notiz am Plan-Ordner hat keinen Code-Block und kein Sprungziel; Pfad und Zeilen stehen vorn im Text, eine Notiz der Art Risiko verliert dort ihre Kennzeichnung. Wer nur in andere Ordner oder in ein nicht eingetragenes Repository schreibt, wird nicht mehr nach einer Erklärung gefragt. Mehrfach vorhandene relative Pfade regelt weiter ADR 086. Die Ablehnung von Dateien außerhalb entfällt mit ADR 092.
