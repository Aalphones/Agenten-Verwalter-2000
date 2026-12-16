# ADR 097 — Git unter Speichermangel: Starts ohne Fehlerfenster, sichtbare Lücken, Laden nur bei Änderung

**Status:** angenommen · **Datum:** 2026-12-16

## Kontext

Ist die Speicherzusage von Windows (Arbeitsspeicher plus Auslagerungsdatei) erschöpft, scheitert der Start von `git.exe`, bevor Git läuft: mit Exit-Code 0xC0000142 (eine DLL ließ sich nicht initialisieren) oder 0xC000012D (Zusage erschöpft). Windows meldet das mit einem modalen Fenster, und der Prozess endet erst nach dem Klick auf „OK“ — so lange wartet der Git-Aufruf des Verwalters. Das Systemprotokoll des Entwicklungsrechners verzeichnete bis zum 2026-12-16 95 solcher Fenster für `git.exe`.

Endet der Aufruf, sieht der Verwalter einen gewöhnlichen Fehler („Exit-Code -1073741502“). Mehrere lesende Aufrufer werten einen Fehler still als „nichts gefunden“: die Commit-Suche (`changes/scan.rs`), die Worktree-Liste (`worktrees::listed_worktrees`) und optionale Einträge in `changes::load`. Die Commit-Suche läuft je Git-Befehl des Agenten genau einmal; eine verpasste Zuordnung fehlt dauerhaft in den Changes.

Zugleich erzeugt der Verwalter selbst Last: die Oberfläche fragt alle 5 s die Changes (in „Dateien“ zweimal) und den Git-Zustand ab, und die Commit-Suche läuft nach jedem Befehl, der „git“ enthält. Jede Abfrage startet je Quelle und Ordner mehrere Git-Prozesse in eigenen Threads.

## Optionen

- **(a) Nur die Auslagerungsdatei vergrößern** — verworfen als alleinige Maßnahme: beseitigt die Ursache nur auf diesem Rechner; jeder andere Rechner mit knappem Speicher zeigt wieder Fenster und stille Lücken. Als Systemmaßnahme weiter sinnvoll.
- **(b) Fehlermodus, Wiederholung, Deckel und Zählerabgleich** — gewählt: unterdrückt das Fenster an der Wurzel, fängt kurze Engpässe ab, senkt die Spitzenlast und macht verbleibende Lücken sichtbar, ohne jede Aufrufstelle anzufassen.
- **(c) Fehler an jeder Aufrufstelle durchreichen statt eines Zählers** — verworfen: die stillen Stellen werten einen Fehler bewusst als leer (ein fehlender Commit, ein entfernter Worktree); sie alle umzubauen ist breit und fehleranfällig. Der Zähler erkennt jeden endgültigen Startfehler an drei Einstiegspunkten.
- **(d) Dateisystem-Beobachter statt eines Ereignisses** — verworfen: ein Beobachter kostet je Worktree Ressourcen, auch wenn niemand hinsieht; das Ereignis entsteht aus Signalen, die der Kern schon hat.
- **(e) Ausstehende Commit-Suchen weiter nur im Speicher** — verworfen: nach einem Absturz oder Neustart der App fehlte die Zuordnung dauerhaft.

## Entscheidung

**Fehlermodus.** `processes::suppress_error_dialogs` setzt als erste Anweisung in `main` — vor den Unterbefehlen `standalone`, `codex` und `codex-hook` — `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX)`. Der erste Wert unterdrückt das Fenster bei gescheiterter Initialisierung, der zweite das Absturzfenster der Windows-Fehlerberichterstattung; beide hielten sonst den wartenden Aufrufer fest. Kindprozesse erben den Modus.

**Ein Start für jeden Git-Prozess.** `git::spawn_git` ist die einzige Stelle, die `git` startet. Als Startfehler gilt ein OS-Fehler 8, 1450 oder 1455 beim Anlegen des Prozesses (kein Speicher, keine Systemressourcen, Auslagerungsdatei zu klein) oder ein Exit-Code 0xC0000142, 0xC000012D oder 0xC0000017. Ein Startfehler wird nach 500 ms und nach weiteren 2000 ms wiederholt, auch bei schreibenden Befehlen: ein so gescheiterter Prozess hat keine Zeile Git ausgeführt. Scheitert auch der dritte Versuch, zählt `git::start_failures` hoch, und der Aufruf endet mit `CommandError::GitStart` („Git konnte nicht starten: Windows hat nicht genug Speicher (Code 0xC000012D).“). Jeder andere Fehler bleibt wie bisher (`GitNotFound`, `Io`, `Git`). Die Wiederholung bei `index.lock` umschließt weiter den ganzen Versuch.

**Deckel für lesende Aufrufe.** Höchstens vier lesende Git-Prozesse laufen gleichzeitig; ein weiterer wartet höchstens 30 s und läuft danach ohne Platz, damit ein hängender Prozess nicht alle anderen festhält. Zwischen zwei Startversuchen ist der Platz frei. Schreibende Befehle stößt der Benutzer einzeln an; sie warten nie.

**Zählerabgleich statt Teilergebnis.** `changes_load`, `git_status` und `report::load` lesen den Zähler vor ihrer Arbeit und prüfen danach mit `git::ensure_no_start_failure_since`, ob seither ein Start endgültig scheiterte. Dann liefern sie statt des Ergebnisses den Satz „Die Änderungsliste / Der Git-Zustand / Der Bericht ist unvollständig: Git konnte zwischendurch nicht starten, meist fehlt Windows Speicher. Gleich noch einmal versuchen.“ Die Oberfläche behält dabei die letzten guten Changes und den letzten guten Git-Zustand.

**Laden nur bei Änderung.** Statt des 5-s-Takts sendet der Kern das Ereignis `changes://changed` (`ChangesChangedEvent { projectId, sessionId }`) nach dem Ende eines dateischreibenden Werkzeugs (auch eines Unteragenten), eines Befehls oder Hintergrundlaufs, nach einem Zeitfenster für die Commit-Suche und nach einer neuen Commit-Zuordnung — am Ende, weil `ToolStarted` die Datei meldet, bevor sie geschrieben ist. Die Oberfläche (`useReloadOnChanges`, gemeinsam für Changes und Git-Zustand) lädt 1,5 s nach dem letzten Ereignis ihres Vorhabens neu, damit mehrere Werkzeuge in Folge ein Laden auslösen. Dazu laden Changes und Git-Zustand wie bisher bei Statuswechsel und Fenster-Fokus und alle 60 s, solange die Ansicht sichtbar ist; der Rückfall läuft jetzt auch bei ruhendem Agenten, damit Änderungen von Hand erscheinen. Nicht sichtbare Ansichten laden beim Sichtbarwerden.

**Commit-Suche.** Sie läuft nur nach Befehlen, die committen können, und meldet neu zugeordnete Commits an die Oberfläche. Ein Befehl kann committen (`may_commit` in `agents/claude/translate.rs`), wenn (a) sein kleingeschriebener Text `commit`, `.sh`, `.ps1`, `.cmd` oder `.bat` enthält — ein Commit-Helfer oder ein Skript, dessen Inhalt der Befehl nicht verrät — oder (b) ein Git-Aufruf in ihm den Unterbefehl `merge`, `rebase`, `cherry-pick`, `revert`, `pull` oder `am` hat. Für (b) zerlegt die Prüfung den Befehl in Wörter (Anführungszeichen fassen ein Wort zusammen) und Trenner (`;`, `&`, `|`, Klammern, Zeilenumbruch), erkennt ein Git-Programm am Dateinamen `git` oder `git.exe` mit beliebigem Pfad und überspringt globale Optionen samt Wert (`-c`, `-C`, `--git-dir`, `--work-tree`, `--namespace`, `--config-env`, `--super-prefix`). `git status`, `git diff`, `git log`, `git fetch`, `git push` und `echo "git merge"` lösen keine Suche mehr aus. Ihre Zeitfenster liegen in SQLite (`pending_commit_scans`, Migration 034), bis eine Suche ohne Startfehler durchlief; eine gescheiterte Suche läuft nach 30 s, nach weiteren 300 s und beim nächsten App-Start erneut, Fenster älter als 7 Tage verfallen. Je Session läuft höchstens eine Suche; weitere Anstöße merken sich einen Folgedurchlauf, der alle gespeicherten Fenster der Session nimmt.

## Konsequenzen

- Weder die App noch ihre Kindprozesse zeigen Windows-Fehlerfenster; Abstürze rufen auch die Windows-Fehlerberichterstattung nicht mehr auf.
- Ein endgültiger Startfehler irgendwo markiert gleichzeitige Ladevorgänge als unvollständig, auch wenn er einen anderen Ordner betraf — lieber einmal zu oft neu laden als still zu wenig zeigen.
- Das Fazit einer Umsetzung liest den Bericht über `report::load`; scheitert dabei ein Git-Start, entsteht kein Fazit, und das gespeicherte bleibt. Von selbst wird es nicht neu angestoßen: die Leiste „Fazit fehlgeschlagen.“ zeigt den Satz „Der Bericht ist unvollständig …“ samt „Neu schreiben“.
- Während der Pause von 30 s bzw. 300 s nach einer gescheiterten Commit-Suche wartet auch die Zuordnung neuer Commits derselben Session; danach nimmt ein Durchlauf alle gespeicherten Fenster auf einmal.
- Ein Startfehler verlängert einen Git-Aufruf um bis zu 2,5 s Pause; ein lesender Aufruf kann zusätzlich bis zu 30 s auf einen Platz warten.
- Änderungen von Hand (Editor oder Terminal außerhalb des Agenten) erscheinen erst bei Fokuswechsel, Statuswechsel oder spätestens nach 60 s.
- Ein Git-Aufruf, der als Zeichenkette an eine fremde Shell geht (`bash -c "git merge main"`), gilt nicht als möglicher Commit; ein dabei entstandener Commit bleibt der Session unzugeordnet. Mit `commit` im Befehl (`bash -c "git commit …"`) greift Regel (a).
- 🟡 Dass jeder Kindprozess den Modus erbt, ist angenommen (Rust setzt beim Start kein `CREATE_DEFAULT_ERROR_MODE`) und im laufenden Verwalter zu prüfen: der Fehlermodus eines Kindprozesses (`NtQueryInformationProcess`, Klasse 12) hat Bit 0 = 0. Ob der Modus das Fenster bei 0xC0000142 unterdrückt, zeigt das Systemprotokoll: nach einem Ereignis 2004 folgt kein Ereignis 26 für `git.exe` mehr.
