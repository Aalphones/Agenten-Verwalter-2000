# 081 — Speicheranzeige und Schutz vor verwaisten Agenten

**Status:** angenommen · **Datum:** 2026-12-02

## Kontext

Am 2026-12-02 um 11:11 stürzte der Verwalter ab, weil die Speicherzusage von Windows (RAM plus Auslagerungsdatei) voll war; neue Prozesse und Git-Befehle scheiterten. Treiber waren die Agenten: rund 450–650 MB je Session samt Hilfsprozessen, dazu eine verwaiste Claude-Kommandozeile mit 3,5 GB, die zu keinem Fenster des Verwalters mehr gehörte. Beim Beenden einer Session starb nur die Wurzel des Prozessbaums; ihre Kinder überlebten.

## Optionen

- **(a) Job Object um den Verwalter selbst** — verworfen: der Updater (`app_update/swap.rs`) startet aus dem Verwalter und muss dessen Ende überleben; ein Job um den eigenen Prozess risse ihn mit.
- **(b) Job Object je Kindprozess** — gewählt: nur Claude-Prozess und `codex app-server` kommen hinein, ihre Kinder erben die Mitgliedschaft; Updater, Terminal und kurzlebige Hilfsaufrufe bleiben draußen.
- **(c) Nur Baum-Abschuss** — allein zu schwach: es greift nur, wenn der Verwalter selbst beendet, nicht wenn er stirbt.

## Entscheidung

- Je App-Lauf ein Job Object mit `KILL_ON_JOB_CLOSE`, Handle nie geschlossen; `memory::job::adopt` nimmt den Prozess direkt nach dem Start auf (nur in `agents/claude/process.rs` und `codex/rpc.rs`).
- Zusätzlich schießt `retire_process` nach der Gnadenfrist den ganzen Baum ab (`processes::kill_process_tree`), für Ruhefrist und „Agent beenden“ gleichermaßen.
- „Waise beenden“ schießt nur, wenn PID, Startzeit (auf die Millisekunde) und Waisen-Eigenschaft in einem frischen Schnappschuss noch stimmen.
- Ab Stufe Gelb (85 % Zusage) gilt die halbe Ruhefrist; der Reaper liest die Stufe bei jedem Durchlauf.

## Konsequenzen

- Stirbt der Verwalter, auch per Task-Manager, enden Agenten samt Kindern; der Updater überlebt.
- Kleines Wettlauf-Fenster: Kinder, die der Prozess zwischen Start und Aufnahme in den Job startet, liegen außerhalb. Die Claude-Kommandozeile startet MCP-Server erst nach der Initialisierung, das Fenster ist klein.
- Schlägt die Aufnahme fehl, läuft der Start weiter, ohne Schutz; die Meldung geht nur auf die Fehlerausgabe des Verwalters, nicht ins Session-Log (der Startpfad kennt die Session nicht).
- Ein Agent, der im Hintergrund ruhte und per Ruhefrist beendet wird, verliert seine Hilfsprozesse jetzt sicher; das war vorher Zufall.
