// Beispiel, nicht aus der Datenbank: was das neue Fazit (Sonnet) und die neue Ordnung (Haiku)
// zu den echten Einträgen in daten.js liefern würden. Texte stützen sich nur auf die echten Einträge.
window.BEISPIEL = {
  fazit: {
    tldr: 'Die Bibliothek ist jetzt ein eigener Bereich, in dem du Dateien suchst, ansiehst, bearbeitest, anlegst und löschst; in der echten App lief davon noch nichts.',
    changes: [
      { text: 'Bibliothek als eigener Bereich mit Baum, Übersicht, Dateiansicht und Suche im Inhalt', sub: 'Knopf „Bibliothek“ in der Seitenleiste', phase: '3', stop: 0 },
      { text: 'Dateien im Editor bearbeiten; Entwürfe bleiben bis Speichern oder Verwerfen erhalten', sub: 'Ungespeichertes ist an Datei, Ordner und Knopf markiert', phase: '4', stop: 0 },
      { text: 'Neue Datei am Ordner anlegen, Löschen mit „Rückgängig“', sub: 'Gelöschtes liegt 30 Tage im Papierkorb', phase: '5', stop: 1 },
      { text: 'Gespeichertes wird nach ~\\.claude gespiegelt', sub: '„gespiegelt“ steht nur bei bytegleicher Kopie', phase: '1', stop: 3 },
      { text: 'Vorschau von Markdown und HTML über eine eigene Adresse mit eigenem Token', sub: 'getrennt vom Token der Artefakte', phase: '2', stop: 0 },
      { text: 'Strg K springt ins Suchfeld der Bibliothek; der alte Suchdialog ist entfernt', sub: 'sieben Dateien und ein Befehl weniger', phase: '6', stop: 0 },
    ],
    todo: [
      { kind: 'must', text: 'Einmal in der echten App durchklicken', sub: 'Alle sechs Phasen sind nur kompiliert oder auf einer Prüfseite mit nachgestelltem Kern gesehen', phase: '5', stop: 3 },
      { kind: 'risk', text: 'HTML-Dateien der Bibliothek dürfen den ganzen Bibliotheks-Bereich lesen', sub: 'Folge der Vorschau-Freigabe (CSP)', phase: '2', stop: 0 },
      { kind: 'risk', text: 'Entwurf geht verloren, wenn nach dem Löschen weiter gelöscht wird', sub: '„Rückgängig“ holt ihn nur bis dahin zurück', phase: '5', stop: 1 },
      { kind: 'risk', text: 'Listenzeichen nur in der Bibliothek repariert', sub: 'Chat und andere Markdown-Stellen ungeprüft', phase: '4', stop: 5 },
      { kind: 'note', text: 'Fremde Änderung an der Kopfzeile mitcommittet', sub: 'auf deine Anweisung, eigener Commit', phase: '1', stop: 7 },
    ],
    check: [
      { text: 'Seitenleiste → „Bibliothek“, eine Datei über Strg K suchen und öffnen', phase: '6', stop: 0 },
      { text: 'Datei ändern und speichern: Statuszeile zeigt „gespiegelt“', phase: '4', stop: 3 },
      { text: 'Am Ordner „+“ → neue Datei anlegen, löschen, „Rückgängig“', phase: '5', stop: 3 },
      { text: 'Eine HTML-Datei öffnen: Vorschau lädt, fehlende Datei zeigt 404', phase: '2', stop: 2 },
    ],
    decisions: [
      { text: 'Papierkorb per Kopie statt Verschieben', sub: 'Bibliothek und Papierkorb liegen oft auf verschiedenen Laufwerken', phase: '1', stop: 2 },
      { text: 'Eigener Token für die Bibliothek', sub: 'eine Artefakt-Adresse öffnet keine Bibliotheksdatei', phase: '2', stop: 0 },
      { text: 'lang-markdown bleibt auf 6.5.2', sub: '6.5.3 ist jünger als die Alterssperre für Pakete', phase: '4', stop: 2 },
    ],
    // Aus den Schaubildern von Phase 1 und 2 zusammengesetzt; + neu, ~ geändert.
    picture: {
      flow: {
        caption: 'Lesen, Speichern, Löschen und Vorschau',
        mermaid: `flowchart LR
  UI["Bereich Bibliothek: Baum, Editor, Vorschau"]:::add --> CMD["Befehle vault_*"]:::add
  CMD --> GATE{"Eine Pfadregel"}:::add
  GATE --> W["Speichern"]:::add
  GATE --> D["Löschen"]:::add
  D --> T["Papierkorb · 30 Tage"]:::add
  T --> R["Zurückholen"]:::add
  W --> M["Spiegeln nach ~/.claude"]:::add
  R --> M
  CMD --> S["Index nachziehen"]:::chg
  UI --> PV["Vorschau-Adresse /bibliothek/"]:::add
  PV --> TK{"Bibliotheks-Token"}:::add
  TK --> GATE
  classDef add stroke:#16803c,stroke-width:2px
  classDef chg stroke:#a86a00,stroke-width:2px`,
      },
      arch: {
        caption: 'Wo die Teile liegen',
        mermaid: `flowchart TB
  subgraph Oberfläche
    LIB["features/vault: Baum, Editor, Dialoge"]:::add
    ST["stores/library"]:::add
  end
  subgraph Core
    CMDS["commands/vault.rs"]:::chg
    EDIT["vault/edit.rs: Pfadregel, Papierkorb, Spiegel"]:::add
    SRV["artifacts/server.rs: Bibliotheks-Token"]:::chg
    IDX["vault/search.rs: 200 Treffer"]:::chg
  end
  LIB --> ST --> CMDS --> EDIT
  LIB --> SRV --> EDIT
  CMDS --> IDX
  classDef add stroke:#16803c,stroke-width:2px
  classDef chg stroke:#a86a00,stroke-width:2px`,
      },
    },
  },
  // Je Phase: TL;DR in einem Satz, Gewicht je Stopp (Index wie in tidy.stops), Schwere je Befund.
  phases: {
    1: { tldr: 'Speichern, Löschen und Zurückholen laufen über eine gemeinsame Pfadregel; Gelöschtes bleibt 30 Tage im Papierkorb.',
      weights: ['figure', 'check', 'check', 'routine', 'routine', 'check', 'routine'],
      extra: [{ title: 'Fremde Kopfzeilen-Änderung im Commit', kind: 'flow', look: 'Gehört nicht zur Phase; auf Anweisung als eigener Commit mitgenommen.', ids: ['n9'], weight: 'check' }] },
    2: { tldr: 'Bibliotheksdateien sind unter einer eigenen Vorschau-Adresse mit eigenem Token abrufbar.',
      weights: ['check', 'routine', 'check'] },
    3: { tldr: 'Die Bibliothek ist ein eigener Bereich mit Baum, Übersicht, Dateiansicht und Suche im Inhalt.',
      weights: ['routine', 'routine', 'routine', 'check'], severity: { 4: 'should' } },
    4: { tldr: 'Dateien lassen sich im Editor bearbeiten; Entwürfe bleiben bis zum Speichern oder Verwerfen erhalten.',
      weights: ['check', 'routine', 'routine', 'check', 'routine', 'check'] },
    5: { tldr: 'Im Baum lassen sich Dateien neu anlegen und mit „Rückgängig“ löschen.',
      weights: ['check', 'check', 'routine', 'check'] },
    6: { tldr: 'Strg K springt ins Suchfeld der Bibliothek; der alte Suchdialog ist entfernt.',
      weights: ['routine', 'routine', 'check'] },
  },
  facts: { commits: 9, files: 61, added: 4210, removed: 1388 },
};
