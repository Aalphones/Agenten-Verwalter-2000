export const MEMORY_TITLE = 'Speicher';
export const OWNERS_TITLE = 'Wer belegt';
export const PLACEMENT_TITLE = 'Wo es liegt';
export const SESSIONS_TITLE = 'Sessions';
export const PROGRAMS_TITLE = 'Andere Programme';
export const PROGRAMS_HINT = 'größte 5';

export const OWNER_ORPHAN = 'Waisen ohne Verwalter';
export const OWNER_APP = 'Verwalter-Fenster';
export const OWNER_OTHERS = 'Andere Programme';
export const OWNER_REST = 'Windows und weitere Programme';
export const OWNER_REST_SHORT = 'Windows u. a.';

export const PLACEMENT_RAM = 'Im RAM';
export const PLACEMENT_SWAP = 'Ausgelagert auf die Festplatte';
export const PLACEMENT_RESERVED = 'Zugesagt, noch nicht belegt';
export const PLACEMENT_RESERVED_INFO =
  'Programme haben sich diesen Speicher reserviert, aber noch nicht benutzt. Er zählt trotzdem gegen die Grenze: ist sie erreicht, startet kein Programm mehr.';
export const NOT_MEASURABLE = 'nicht messbar';

export const SHOW_LESS = 'Weniger anzeigen';
export const CONFIRM_RUNNING = 'Antwort läuft und bricht ab.';
export const CONFIRM_BACKGROUND = 'Hintergrund-Aufgabe endet mit.';
export const CONFIRM_ACTION = 'Agent beenden';
export const CONFIRM_CANCEL = 'Abbrechen';
export const RETIRE_TITLE =
  'Agent beenden — die Session bleibt und läuft bei der nächsten Nachricht wieder an';
export const KILL_ORPHAN_TITLE = 'Prozess samt Hilfsprozessen beenden';
export const UNKNOWN_SESSION = 'Unbekannte Session';
export const LOAD_ERROR = 'Speicher nicht ladbar';

export function moreLabel(count: number): string {
  return `${String(count)} weitere anzeigen`;
}

export function helperLabel(count: number): string {
  return `+${String(count)} ${count === 1 ? 'Hilfsprozess' : 'Hilfsprozesse'}`;
}

export function idleRuleText(isShortened: boolean, minutes: number): string {
  return isShortened
    ? `Speicher knapp: ruhende Agenten enden schon nach ${String(minutes)} Min.`
    : `Ruhende Agenten enden nach ${String(minutes)} Min.`;
}

export function processesLabel(count: number): string {
  return `${String(count)} ${count === 1 ? 'Prozess' : 'Prozesse'}`;
}

export function endButtonLabel(name: string): string {
  return `${name} beenden`;
}

export function retiredText(name: string, freed: string): string {
  return `${name}: Agent beendet, Session bleibt · ${freed} frei`;
}

export function orphanKilledText(freed: string): string {
  return `Waise beendet · ${freed} frei`;
}

export function orphanMeta(startedAt: string): string {
  return `läuft seit ${startedAt} · ohne Verwalter`;
}

export function orphanName(image: string): string {
  return `Verwaister Prozess (${image})`;
}
