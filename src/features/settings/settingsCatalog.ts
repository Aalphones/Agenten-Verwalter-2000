import { SETTING_INFO } from '@/features/sessions-overview/overviewTexts';
import type { Settings } from '@/lib/bindings/Settings';

// Alle Zeilen der Einstellungsseite: Name, ⓘ-Text, Kategorie, Abschnitt (ADR 054).
// Neue Zeile = Eintrag hier + Zweig in `renderRow`.

export type SettingsCategoryId = 'general' | 'agent' | 'skills' | 'skins' | 'app';

/** Wofür ein Punkt an einer Kategorie in der Leiste steht. */
export type SettingsAttention = 'update' | 'environment';

export interface SettingsCategory {
  id: SettingsCategoryId;
  label: string;
  summary: string;
}

/** In der Reihenfolge der Leiste. */
export const SETTINGS_CATEGORIES: readonly SettingsCategory[] = [
  { id: 'general', label: 'Allgemein', summary: 'Konto · Darstellung' },
  { id: 'agent', label: 'Agent', summary: 'Modelle · Modus · Claude Code · Codex · Gemini' },
  { id: 'skills', label: 'Bibliothek', summary: 'Ordner · Abgleich · Suche' },
  { id: 'skins', label: 'Skins', summary: 'Figuren · Stil · Pakete' },
  { id: 'app', label: 'App', summary: 'Version · Ordner · Rechte · Aufräumen · Speicher' },
];

interface EntryData {
  category: SettingsCategoryId;
  section: string;
  label: string;
  /** Die Erklärung hinter dem ⓘ. */
  info: string;
  /** Weitere Wörter, über die die Suche die Zeile findet, ohne dass sie im Namen oder ⓘ-Text stehen. */
  keywords?: string;
  /** Fehlt `isShown`, steht die Zeile immer da. */
  isShown?: (settings: Settings, context: ShownContext) => boolean;
}

/** Was außer den Einstellungen darüber entscheidet, ob eine Zeile steht. */
export interface ShownContext {
  /** Codex ist auf diesem Rechner gefunden und angemeldet. */
  hasCodex: boolean;
  /** Die Antigravity CLI (`agy`) ist gefunden; angemeldet muss sie dafür nicht sein. */
  hasGemini: boolean;
}

function hasLibraryDir(settings: Settings): boolean {
  return settings.libraryDir !== null;
}

// Die Schlüsselreihenfolge ist die Anzeigereihenfolge.
const ENTRY_DATA = {
  claudeAccount: {
    category: 'general',
    section: 'Konto',
    label: 'Claude-Konto',
    info: 'Das Konto, mit dem die Claude-Kommandozeile angemeldet ist. „Konto wechseln“ startet deren Anmeldung (claude auth login) in einem eigenen Fenster und im Browser; Schließen des Fensters bricht ab. Gilt für jeden Agenten, der danach startet.',
  },
  codexAccount: {
    category: 'general',
    section: 'Konto',
    label: 'Codex-Konto',
    info: 'Meldet Codex mit deinem ChatGPT-Konto an. Erst dann bietet der Verwalter Codex in der Modellwahl an.',
  },
  geminiAccount: {
    category: 'general',
    section: 'Konto',
    label: 'Gemini-Konto',
    info: 'Meldet Gemini über die Antigravity CLI (agy) mit deinem Google-Konto an, in einem eigenen Fenster und im Browser. ‚Konto wechseln‘ meldet das bisherige Konto zuerst ab, auch für agy im Terminal. Erst nach der Anmeldung bietet der Verwalter Gemini in der Modellwahl an.',
  },
  colorScheme: {
    category: 'general',
    section: 'Darstellung',
    label: 'Farbschema',
    info: 'System folgt der Windows-Einstellung für hell oder dunkel.',
  },
  terminalPlacement: {
    category: 'general',
    section: 'Darstellung',
    label: 'Terminal',
    info: 'Wo das Terminal neben dem Chat erscheint: unten unter der Ansicht oder als Spalte rechts. Ein- und ausblenden mit dem Knopf >_ oder Strg+Ö.',
  },
  notePlacement: {
    category: 'general',
    section: 'Darstellung',
    label: 'Notiz',
    info: 'Wo die Notiz des Vorhabens erscheint. Sie liegt außerhalb des Arbeitsordners, Agenten sehen sie nicht.',
  },
  defaultModel: {
    category: 'agent',
    section: 'Agent',
    label: 'Standardmodell',
    info: 'Mit dieser Betriebsart und diesem Modell startet die erste Session eines neuen Vorhabens; weitere Sessions übernehmen den Stand der letzten. In der Session vor dem Start über die Eingabeleiste änderbar.',
    keywords: 'Betriebsart Claude Codex Gemini LM Studio Autark lokal',
  },
  defaultMode: {
    category: 'agent',
    section: 'Agent',
    label: 'Standard-Modus',
    info: 'Wie selbstständig der Agent arbeitet und wie gründlich er nachdenkt. Gilt für neue Vorhaben; in der Session mit Umschalt + Tab bzw. über die Eingabeleiste wechselbar.',
  },
  modelProviders: {
    category: 'agent',
    section: 'Modellanbieter',
    label: 'Modellanbieter für Autark',
    info: 'Verwaltet die HTTPS-Adressen und API-Schlüssel externer Modellanbieter. Windows speichert die Schlüssel für dein Benutzerkonto auf diesem Rechner. Die Liste zeigt an, ob ein Schlüssel gespeichert ist.',
    keywords: 'Cloud OpenAI Venice API Schlüssel Zugangsdaten Standardmodell Modellsuche',
  },
  cloudLimits: {
    category: 'agent',
    section: 'Modellanbieter',
    label: 'Kostengrenzen',
    info: 'Tages- und Monatsgrenze gelten für alle Cloud-Modellanfragen dieses Verwalters. Ein leeres Feld schaltet die jeweilige Grenze aus. 0 USD sperrt alle Anfragen. Offene Anfragen zählen bis zur Abrechnung geschätzt mit: mit dem höchsten abgerechneten Betrag desselben Modells und Tarifs, ohne Beleg mit ihrer Höchstgrenze.',
    keywords: 'Cloud Budget Limit USD Tag Monat Kosten Rest offen',
  },
  markUnsourced: {
    category: 'agent',
    section: 'Agent',
    label: 'Angaben ohne Fundstelle',
    info: 'Unterstreicht Pfade, Datei:Zeile und Zahlen ab zwei Ziffern, die in keiner Werkzeug-Ausgabe derselben Antwort vorkommen.',
  },
  autoCompactStations: {
    category: 'agent',
    section: 'Umsetzungen',
    label: 'Automatisch zusammenfassen',
    info: 'Fasst den Verlauf einer Station automatisch zusammen, sobald ihr Kontext die Schwelle erreicht; danach arbeitet sie mit einer Kurzfassung weiter. Spart Kontingent, weil jeder weitere Schritt weniger Verlauf mitliest. Gilt nur für Stationen einer Umsetzung unter Claude, nie für einzelne Sessions und nie für Stationen unter Codex, Gemini oder LM Studio —in einer Session fasst du mit /compact selbst zusammen. Wirkt ab dem nächsten Start einer Station.',
  },
  autoCompactThreshold: {
    category: 'agent',
    section: 'Umsetzungen',
    label: 'Zusammenfassen ab',
    info: 'Kontextgröße, ab der eine Station zusammenfasst. Niedriger spart mehr, fasst aber öfter zusammen, und jede Zusammenfassung verliert Einzelheiten. Bei 250k fasst eine Station meist höchstens zweimal zusammen.',
    isShown: (settings: Settings): boolean => settings.autoCompactStations,
  },
  autoContinueAtLimit: {
    category: 'agent',
    section: 'Umsetzungen',
    label: 'Nach Kontingent-Limit automatisch weiter',
    info: 'Stoppt das Kontingent-Limit eine Station oder eine einzelne Session, wartet der Verwalter, bis es sich zurücksetzt, und schickt sie dann selbst weiter — so läuft eine Umsetzung über Nacht durch. Solange eine Station läuft oder eine Session aufs Kontingent wartet, geht der Rechner nicht in den Ruhezustand; der Bildschirm darf ausgehen. Zuklappen schickt ihn trotzdem schlafen, das regelt Windows unter „Beim Zuklappen“. Eine eigene Nachricht an die wartende Session ersetzt das automatische Weiter.',
  },
  maxRunningStations: {
    category: 'agent',
    section: 'Umsetzungen',
    label: 'Gleichzeitig laufende Stationen',
    info: 'So viele Stationen laufen höchstens gleichzeitig, über alle Umsetzungen zusammen. Eine weitere wartet, bis eine fertig ist oder auf dich wartet, und startet dann von selbst. Jede laufende Station kann Bau- und Testläufe starten, die mehrere Gigabyte Speicher belegen. Unbegrenzt: es zählt nur die Reihenfolge im Plan. Von Hand starten geht immer.',
    keywords: 'Speicher parallel gleichzeitig Welle Obergrenze',
  },
  reportEnabled: {
    category: 'agent',
    section: 'Umsetzungen',
    label: 'Review-Bericht',
    info: 'Stationen einer Umsetzung erklären ihre Änderungen, Befunde und Bildschirmfotos im Reiter „Review“; am Ende einer Phase ordnet Haiku die Einträge. Aus: Stationen bekommen weder die Werkzeuge noch die Anweisung dazu und schreiben ihren Bericht wieder nach ihren Skills, der Reiter „Review“ verschwindet. Gespeicherte Berichte bleiben erhalten und erscheinen nach dem Einschalten wieder. Wirkt ab dem nächsten Start einer Station.',
  },
  cliVersion: {
    category: 'agent',
    section: 'Claude Code',
    label: 'Claude-Version',
    info: 'Die Version der Claude-Kommandozeile, die der Verwalter für seine Agenten startet. „Aktualisieren“ führt claude update aus. Laufende Agenten behalten ihre alte Version bis zu ihrem nächsten Start; ist die Datei dabei gesperrt, schlägt die Aktualisierung fehl — dann die Sessions pausieren und es erneut versuchen.',
  },
  codexVersion: {
    category: 'agent',
    section: 'Codex',
    label: 'Codex-Version',
    info: 'Die Version der Codex-Erweiterung in VS Code, aus der der Verwalter Codex startet. Die Zeile steht nur da, wenn Codex auf diesem Rechner gefunden und angemeldet ist. „Aktualisieren“ führt code --install-extension openai.chatgpt aus; neue Modelle erscheinen danach in der Modellwahl. Laufende Sessions behalten ihre alte Version bis zu ihrem nächsten Start. Liegt Codex nicht in der Erweiterung (eigener Pfad), kann der Verwalter es nicht aktualisieren.',
    keywords: 'GPT Astra Sol Luna Modelle Update',
    isShown: (_settings: Settings, context: ShownContext): boolean => context.hasCodex,
  },
  geminiVersion: {
    category: 'agent',
    section: 'Gemini',
    label: 'Gemini-Version',
    info: 'Die Version der Antigravity CLI (agy), mit der der Verwalter Gemini startet. ‚Aktualisieren‘ führt agy update aus; neue Modelle erscheinen danach in der Modellwahl. Laufende Sessions behalten ihre Version bis zu ihrem nächsten Start. Von selbst aktualisiert sich agy im Verwalter nicht.',
    keywords: 'Antigravity agy Google Update',
    isShown: (_settings: Settings, context: ShownContext): boolean => context.hasGemini,
  },
  libraryDir: {
    category: 'skills',
    section: 'Bibliothek',
    label: 'Ordner',
    info: 'Ein Ordner für Anweisungen, Skills und Wissen, z. B. auf einem synchronisierten Laufwerk. Enthält er skills, commands, output-styles oder CLAUDE.md, gleicht der Verwalter diese mit ~\\.claude ab und sucht im Wissen unter _vault. Sonst ist der ganze Ordner Wissen. Der Verwalter liest ihn nur; der Suchindex liegt lokal in seinem Datenordner.',
  },
  libraryMirror: {
    category: 'skills',
    section: 'Bibliothek',
    label: 'Abgleich',
    info: 'Vergleicht Skills, Befehle, Ausgabestile und CLAUDE.md im Ordner der Bibliothek mit ~\\.claude nach Inhalt; die Änderungszeit entscheidet nur, welche Seite neuer ist. „Abgleichen“ kopiert, was im Ordner neuer ist oder lokal fehlt, und löscht nie. Die Zeile darunter zeigt den lokalen Skill-Ordner, den jede Session nutzt, und ob die Verknüpfungen (Junctions und symbolische Links unter ~\\.claude und dessen Unterordnern) ihr Ziel erreichen.',
  },
  vaultEnabled: {
    category: 'skills',
    section: 'Bibliothek',
    label: 'Suche',
    info: 'Schaltet Einlesen, Suche (Seitenleiste und Strg+K) und die Werkzeuge der Agenten ein; der Abgleich läuft unabhängig davon. Eingelesen wird beim Start und vor einer Suche, wenn der letzte Abgleich älter als 30 Sekunden ist, und nur, was sich geändert hat. Durchsucht werden bei einer Bibliothek nur CLAUDE.md, AGENTS.md, skills/, commands/, output-styles/, memory/ (nur die Dateien direkt darin) und _vault/; ein Ordner ohne Skills wird ganz durchsucht. hooks/, Logs, settings.json, Dateien mit führendem Punkt und Einträge aus .gitignore oder .vaultignore bleiben draußen. „Grundgerüst anlegen“ schreibt README.md, AGENTS.md und inbox/ nach _vault (bzw. in einen leeren Ordner ohne Skills).',
    isShown: hasLibraryDir,
  },
  skinFigures: {
    category: 'skins',
    section: 'Figuren',
    label: 'Figurenpaket',
    info: 'Figur, Bewegung und Texte der Statuszeile je Werkzeug. „Aus“ zeigt die sachliche Statuszeile ohne Figur.',
  },
  skinAnimations: {
    category: 'skins',
    section: 'Figuren',
    label: 'Animationen',
    info: 'Ob Figuren und Rückmeldungen sich bewegen. Beim ersten Start wie in Windows unter „Animationen anzeigen“.',
  },
  skinCelebrations: {
    category: 'skins',
    section: 'Figuren',
    label: 'Feier-Momente',
    info: 'Kurze Meldung mit Figur, wenn ein Commit fertig ist oder eine Station abschließt – höchstens eine je Antwort.',
  },
  skinEasterEggs: {
    category: 'skins',
    section: 'Figuren',
    label: 'Easter Eggs',
    info: 'Kleine Überraschungen, nur auf eigene Aktion – nie ungefragt mitten in der Arbeit.',
  },
  skinStyle: {
    category: 'skins',
    section: 'Stil',
    label: 'Stilpaket',
    info: 'Farben, Hintergrundbilder von Seitenleiste und Inhalt und das App-Symbol im Fenster und in der Taskleiste. Schrift und Aufbau bleiben.',
  },
  skinPacks: {
    category: 'skins',
    section: 'Pakete',
    label: 'Paketliste',
    info: 'Alle Figuren- und Stilpakete. „Bearbeiten“ öffnet den Editor des Pakets; „Löschen“ wirkt sofort und lässt sich acht Sekunden lang rückgängig machen, danach bleibt das Paket noch 24 Stunden zurückholbar.',
  },
  skinAgentTools: {
    category: 'skins',
    section: 'Agent',
    label: 'Agent darf Skins bearbeiten',
    info: 'Gibt dem Agenten Werkzeuge, um Pakete anzulegen und zu füllen. Gilt ab dem nächsten Start des Agenten; andere Einstellungen kann er nie ändern.',
  },
  skinToolNames: {
    category: 'skins',
    section: 'Agent',
    label: 'Werkzeug-Namen zeigen',
    info: 'Blendet auf dieser Seite neben jeder Aktion den Namen des passenden Agenten-Werkzeugs ein.',
  },
  appVersion: {
    category: 'app',
    section: 'Agenten Verwalter',
    label: 'Version',
    info: 'Die Version dieses Verwalters. „Erneut prüfen“ fragt die GitHub-Releases ab. Ein Update lädt die neue Datei, prüft ihre Prüfsumme und startet den Verwalter neu; laufende Agenten werden dabei unterbrochen.',
  },
  workspaces: {
    category: 'app',
    section: 'Ordner',
    label: 'Workspaces',
    info: 'Hier legt die App den Workspace jedes Vorhabens an: Arbeitsordner seiner Sessions und Ablage der Anhänge.',
  },
  diagnosticsLog: {
    category: 'app',
    section: 'Ordner',
    label: 'Diagnose-Protokoll',
    info: 'Hier schreibt der Verwalter mit, wenn etwas hakt: lange Wartezeiten auf Datenbank und Sessions, Aussetzer der Anzeige, den Speicherstand je Minute und jeden Neuaufbau der Anzeige. verwalter.log enthält Zeiten, Zahlen und Fundstellen im Code, keine Chat-Verläufe; stderr.log sammelt Fehlermeldungen des Kerns. Je Datei höchstens 5 MB, ältere Zeilen fallen weg.',
    keywords: 'Log Protokoll Absturz Fehler Diagnose',
  },
  fileAccess: {
    category: 'app',
    section: 'Rechte',
    label: 'Dateizugriff',
    info: 'Ein Agent arbeitet im Workspace seines Vorhabens, in den Haupt-Checkouts von dessen Repositories und in deren Ticket-Worktrees — nicht im übrigen Benutzerverzeichnis.',
  },
  archiveTrim: {
    category: 'app',
    section: 'Aufräumen',
    label: 'Beim Archivieren ausdünnen',
    info: 'Löscht beim Archivieren eines Vorhabens aus dessen Scratchpads, was sich wiederherstellen lässt oder nur Platz kostet: Bau-Ordner wie node_modules und target, Datenbank-Kopien, Modelle, Pakete und jede Datei ab 50 MB. Bilder, HTML-Seiten, Markdown, PDFs, Logs und Skripte bleiben, ebenso alle Artefakte und Anhänge. Bereits archivierte Vorhaben werden beim nächsten täglichen Lauf nachgeholt. Lässt sich nicht rückgängig machen.',
    keywords: 'Aufräumen löschen',
  },
  archivePurge: {
    category: 'app',
    section: 'Aufräumen',
    label: 'Archivierte Vorhaben löschen',
    info: 'Löscht ein archiviertes Vorhaben endgültig, sobald es länger als die Frist im Archiv liegt: Verlauf, Werkzeug-Ausgaben, Scratchpads, Artefakte, Anhänge, Notiz und die Transkripte der Kommandozeile. Danach ist es weder im Archiv zu finden noch wiederherstellbar. Aktive Vorhaben sind nie betroffen; wer ein Vorhaben behalten will, holt es vor Ablauf aus dem Archiv. Der Lauf startet zehn Minuten nach dem App-Start und danach täglich — nie sofort beim Einschalten.',
    keywords: 'Aufräumen',
  },
  archivePurgeDays: {
    category: 'app',
    section: 'Aufräumen',
    label: 'Löschen nach',
    info: 'Wie lange ein Vorhaben nach dem Archivieren erhalten bleibt, 7 bis 365 Tage. Die Zeile darunter zeigt, wie viele Vorhaben der nächste Lauf mit dieser Frist löscht.',
    keywords: 'Aufräumen',
    isShown: (settings: Settings): boolean => settings.archivePurge,
  },
  memoryDisplay: {
    category: 'app',
    section: 'Speicher',
    label: 'Speicheranzeige',
    info: 'Zeigt in der Seitenleiste, wie viel Speicher (RAM + Auslagerung) belegt ist, und listet per Klick die Sessions mit ihrem Verbrauch. Ab 92 % warnt eine Leiste.',
    keywords: 'Speicher RAM Arbeitsspeicher Auslagerung Kachel',
  },
  sessionOverview: {
    category: 'app',
    section: 'Speicher',
    label: 'Session-Übersicht',
    info: SETTING_INFO,
    keywords: 'Sessions Kosten Kontingent Prognose Kachel Übersicht',
  },
  idleRetire: {
    category: 'app',
    section: 'Speicher',
    label: 'Ruhende Agenten beenden',
    info: 'Ein Agent, der so lange nichts tut, wird beendet; die Session bleibt und läuft bei der nächsten Nachricht wieder an. Sessions mit Hintergrund-Aufgabe bleiben verschont.',
    keywords: 'Speicher RAM Ruhe Leerlauf beenden',
  },
  autoStartBrake: {
    category: 'app',
    section: 'Speicher',
    label: 'Automatische Starts bei knappem Speicher',
    info: 'Ist der Speicher (RAM + Auslagerung) so voll, startet der Verwalter nichts mehr von selbst: keine nächste Station einer Umsetzung, keine Folgesession über ‚Automatisch weiter‘, kein Weiter nach dem Kontingent-Limit. Der Start wartet und läuft an, sobald wieder Platz ist. Von Hand starten geht immer. Aus: der Verwalter startet auch bei vollem Speicher; dann können Starts scheitern und die Anzeige abstürzen.',
    keywords: 'Speicher RAM Bremse Start Station automatisch',
  },
} satisfies Record<string, EntryData>;

export type SettingId = keyof typeof ENTRY_DATA;

export interface SettingEntry extends EntryData {
  id: SettingId;
}

export interface SettingGroup {
  category: SettingsCategoryId;
  section: string;
  entries: SettingEntry[];
}

const ENTRY_IDS = Object.keys(ENTRY_DATA) as SettingId[];

export function settingEntry(id: SettingId): SettingEntry {
  const data: EntryData = ENTRY_DATA[id];
  return { id, ...data };
}

/** Die Zeilen, die für diese Einstellungen gelten, in Anzeigereihenfolge. */
export function shownEntries(settings: Settings, context: ShownContext): SettingEntry[] {
  return ENTRY_IDS.map((id: SettingId) => settingEntry(id)).filter(
    (entry: SettingEntry) => entry.isShown === undefined || entry.isShown(settings, context),
  );
}

/** Fasst aufeinanderfolgende Einträge mit gleicher Kategorie und gleichem Abschnitt zusammen. */
export function groupEntries(entries: readonly SettingEntry[]): SettingGroup[] {
  const groups: SettingGroup[] = [];
  for (const entry of entries) {
    const last: SettingGroup | undefined = groups[groups.length - 1];
    if (last !== undefined && last.category === entry.category && last.section === entry.section) {
      last.entries.push(entry);
    } else {
      groups.push({ category: entry.category, section: entry.section, entries: [entry] });
    }
  }
  return groups;
}

export function categoryLabel(id: SettingsCategoryId): string {
  const category: SettingsCategory | undefined = SETTINGS_CATEGORIES.find(
    (candidate: SettingsCategory) => candidate.id === id,
  );
  return category?.label ?? id;
}

/** Beim Öffnen: die erste Kategorie mit Punkt, sonst die zuletzt gewählte, sonst Allgemein. */
export function initialCategory(
  attention: Partial<Record<SettingsCategoryId, SettingsAttention>>,
  last: SettingsCategoryId | null,
): SettingsCategoryId {
  const flagged: SettingsCategory | undefined = SETTINGS_CATEGORIES.find(
    (category: SettingsCategory) => attention[category.id] !== undefined,
  );
  if (flagged !== undefined) {
    return flagged.id;
  }
  return last ?? 'general';
}
