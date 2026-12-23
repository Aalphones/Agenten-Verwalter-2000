import { invoke } from '@tauri-apps/api/core';
import { listen, type Event, type UnlistenFn } from '@tauri-apps/api/event';
import { isLocalMode, isTranslatorMode } from '@/lib/agentChoice';
import type { AgentChoice, TranslatorMode } from '@/lib/agentChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { HandoffStartedEvent } from '@/lib/bindings/HandoffStartedEvent';
import type { Mode } from '@/lib/bindings/Mode';
import type { ModelId } from '@/lib/bindings/ModelId';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import type { SessionOverlap } from '@/lib/bindings/SessionOverlap';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';

const SESSION_CHANGED_EVENT = 'session://changed';
const HANDOFF_STARTED_EVENT = 'session://handoff-started';

/** Alle Sessions, zuletzt aktive zuerst.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} wenn der Core ablehnt */
export function listSessions(): Promise<SessionSummary[]> {
  return invoke<SessionSummary[]>('session_list');
}

/** Laufende Sessions, die im selben Schreib-Ordner arbeiten wie eine andere (ADR 037); ein Eintrag je betroffener Session.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `database` */
export function loadSessionOverlaps(): Promise<SessionOverlap[]> {
  return invoke<SessionOverlap[]>('session_overlaps');
}

/** Legt im Vorhaben eine Session im Status „Neu“ an, ohne Agent; gibt es schon eine, kommt diese zurück.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `internal`, `database` */
export function createSessionInProject(projectId: string): Promise<SessionSummary> {
  return invoke<SessionSummary>('session_create_in_project', { projectId });
}

/** Unterbricht die laufende Antwort; die Session wechselt auf „Pausiert“.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `agentStopped` */
export async function pauseSession(sessionId: string): Promise<void> {
  await invoke('session_pause', { sessionId });
}

/** Setzt eine pausierte Session mit „Mach weiter.“ fort.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `agentStopped` */
export async function resumeSession(sessionId: string): Promise<void> {
  await invoke('session_resume', { sessionId });
}

/** Beendet die Session endgültig.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound` */
export async function cancelSession(sessionId: string): Promise<void> {
  await invoke('session_cancel', { sessionId });
}

/** Beendet den Agenten samt Hilfsprozessen; die Session bleibt und startet bei der nächsten Nachricht neu.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `invalid` (kein laufender Agent) */
export async function retireAgent(sessionId: string): Promise<void> {
  await invoke('session_retire_agent', { sessionId });
}

/** Ändert den Namen der Session (höchstens 60 Zeichen, leer ist ein Fehler).
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `internal` (leerer Name) */
export async function renameSession(sessionId: string, name: string): Promise<void> {
  await invoke('session_rename', { sessionId, name });
}

/** Löscht die Session samt Verlauf endgültig; war es die letzte des Vorhabens, geht das Vorhaben mit.
 *  @returns `true`, wenn das Vorhaben mit gelöscht wurde
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `database` */
export function deleteSession(sessionId: string): Promise<boolean> {
  return invoke<boolean>('session_delete', { sessionId });
}

/** Meldet dem Core die sichtbare Session (`null`: keine); ihr Neues gilt dann als gelesen.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound` */
export async function setViewedSession(sessionId: string | null): Promise<void> {
  await invoke('session_set_viewed', { sessionId });
}

/** Startet den Agenten einer Session im Status „Fehler“ mit vollem Verlauf neu; danach „Pausiert“.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `claudeNotFound`, `io` */
export async function restartSession(sessionId: string): Promise<void> {
  await invoke('session_restart', { sessionId });
}

/** Wirkt sofort.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `agentStopped` */
export async function setSessionModel(sessionId: string, model: ModelId): Promise<void> {
  await invoke('session_set_model', { sessionId, model });
}

/** Übersetzer-Betriebsart und ihr Modell zusammen; `null` wählt deren Standardmodell. Ein anderes
 *  Modell wirkt ab der nächsten Nachricht, ohne Neustart; eine andere Betriebsart geht nur wie bei
 *  `setOperatingMode`.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `agentStopped`, `internal` (die Betriebsart ist fest) */
export async function setSessionAgent(
  sessionId: string,
  operatingMode: TranslatorMode,
  agentModel: string | null,
): Promise<void> {
  await invoke('session_set_agent', { sessionId, operatingMode, agentModel });
}

/** Überträgt eine Wahl aus dem Modellmenü: eine Übersetzer-Betriebsart samt Modell in einem Aufruf,
 *  sonst erst die Betriebsart, falls sie sich ändert, dann das Modell ihrer Seite — auch ein
 *  unverändertes, weil die erneute Wahl ein Ausweichmodell beendet.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} wie die einzelnen Befehle */
export async function applyAgentChoice(
  session: Readonly<Pick<SessionSummary, 'id' | 'operatingMode'>>,
  choice: Readonly<AgentChoice>,
): Promise<void> {
  if (isTranslatorMode(choice.operatingMode)) {
    await setSessionAgent(session.id, choice.operatingMode, choice.agentModel);
    return;
  }
  if (choice.operatingMode !== session.operatingMode) {
    await setOperatingMode(session.id, choice.operatingMode);
  }
  if (isLocalMode(choice.operatingMode)) {
    await setLocalModel(session.id, choice.localModel);
  } else {
    await setSessionModel(session.id, choice.model);
  }
}

/** Die Betriebsart der Session, für Claude und die lokalen; verwirft das Agenten-Modell. Nur, solange ihr Agent nicht arbeitet und noch keinen Verlauf hat (ADR 079).
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `internal` (die Betriebsart ist fest) */
export async function setOperatingMode(
  sessionId: string,
  operatingMode: OperatingMode,
): Promise<void> {
  await invoke('session_set_operating_mode', { sessionId, operatingMode });
}

/** Das LM-Studio-Modell der Session; `null` heißt keines gewählt. Ein ruhender Agent startet dafür mit der
 *  nächsten gesendeten Nachricht neu.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound` */
export async function setLocalModel(sessionId: string, localModel: string | null): Promise<void> {
  await invoke('session_set_local_model', { sessionId, localModel });
}

/** Wirkt sofort.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound`, `agentStopped` */
export async function setSessionMode(sessionId: string, mode: Mode): Promise<void> {
  await invoke('session_set_mode', { sessionId, mode });
}

/** Wirkt mit der nächsten gesendeten Nachricht (der Agent wird dafür neu gestartet).
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound` */
export async function setSessionEffort(sessionId: string, effort: Effort): Promise<void> {
  await invoke('session_set_effort', { sessionId, effort });
}

/** Schaltet den Browser-Zugriff (Claude in Chrome) der Session; wirkt ab dem nächsten Start des Agenten. */
export async function setSessionChrome(sessionId: string, enabled: boolean): Promise<void> {
  await invoke('session_set_chrome', { sessionId, enabled });
}

/** Die letzten Zeilen der Fehlerausgabe und unverstandene Zeilen des Agenten (höchstens 300).
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `sessionNotFound` */
export function getSessionLog(sessionId: string): Promise<string[]> {
  return invoke<string[]>('session_log', { sessionId });
}

/** Meldet jede Änderung an Status, Modell, Modus, Denkaufwand, Kontext und Laufzeit. */
export function onSessionChanged(callback: (summary: SessionSummary) => void): Promise<UnlistenFn> {
  return listen<SessionSummary>(SESSION_CHANGED_EVENT, (event: Event<SessionSummary>) => {
    callback(event.payload);
  });
}

/** Bricht den Countdown von „Automatisch weiter“ ab (ADR 040); ohne Countdown passiert nichts.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} wenn der Core ablehnt */
export async function cancelAutoHandoff(sessionId: string): Promise<void> {
  await invoke('session_cancel_auto_handoff', { sessionId });
}

/** Meldet, dass „Automatisch weiter“ eine Folgesession gestartet hat. */
export function onHandoffStarted(
  callback: (event: HandoffStartedEvent) => void,
): Promise<UnlistenFn> {
  return listen<HandoffStartedEvent>(HANDOFF_STARTED_EVENT, (event: Event<HandoffStartedEvent>) => {
    callback(event.payload);
  });
}
