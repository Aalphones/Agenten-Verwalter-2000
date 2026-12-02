import { create } from 'zustand';
import type { CompareFilter } from '@/lib/bindings/CompareFilter';
import type { ModelId } from '@/lib/bindings/ModelId';

export const SESSION_VIEWS = [
  'chat',
  'files',
  'review',
  'artifacts',
  'note',
  'consumption',
] as const;
export type SessionView = (typeof SESSION_VIEWS)[number];

export const PROJECT_VIEWS = ['overview', 'files', 'artifacts', 'note'] as const;
export type ProjectView = (typeof PROJECT_VIEWS)[number];

export const IMPLEMENTATION_VIEWS = [
  'flow',
  'files',
  'review',
  'artifacts',
  'note',
  'consumption',
] as const;
export type ImplementationViewKind = (typeof IMPLEMENTATION_VIEWS)[number];

export type RenameKind = 'session' | 'project' | 'implementation';

export interface RenameTarget {
  kind: RenameKind;
  id: string;
}

/** Vorbelegung für „Neues Vorhaben“ aus einer Einstiegszeile (ADR 040). */
export interface NewSessionPrefill {
  task: string;
  model: ModelId | null;
  repositoryIds: string[];
}

/** Voreinstellung des Verbrauchsvergleichs: alles, Stufe „Umsetzung“, alle Modelle. */
export const DEFAULT_COMPARE_FILTER: CompareFilter = {
  rangeDays: null,
  stage: 'Umsetzung',
  modelFamily: null,
};

interface SessionsState {
  activeSessionId: string | null;
  /** Reiter der offenen Session; beim Wechsel kommt der zuletzt gewählte Reiter der Ziel-Session zurück. */
  activeView: SessionView;
  /** Session-ID → zuletzt gewählter Reiter; fehlt ein Eintrag, öffnet die Session im Chat. */
  viewBySession: Record<string, SessionView>;
  showNewSession: boolean;
  /** Vorbelegung des Dialogs „Neues Vorhaben“; `null` = leerer Dialog. */
  newSessionPrefill: NewSessionPrefill | null;
  /** `true`: die Einstellungsseite statt Session, Übersicht oder „Neues Vorhaben“. */
  showSettings: boolean;
  /** `true`: der Bereich „Bibliothek“ statt Session, Übersicht oder Einstellungen. */
  showLibrary: boolean;
  /** `true`: der Verbrauchsvergleich über alle Sessions statt Session, Übersicht oder Einstellungen. */
  showConsumptionCompare: boolean;
  /** Filter des Verbrauchsvergleichs; bleibt beim Schließen und Öffnen erhalten. */
  compareFilter: CompareFilter;
  activeProjectId: string | null;
  /** `true`: die Übersicht des Vorhabens `activeProjectId` statt einer Session. */
  showProjectOverview: boolean;
  projectView: ProjectView;
  activeImplementationId: string | null;
  /** `true`: die Umsetzung `activeImplementationId` statt Session, Übersicht oder Einstellungen (ADR 048). */
  showImplementation: boolean;
  implementationView: ImplementationViewKind;
  /** Session oder Vorhaben, dessen Name in der Sidebar gerade bearbeitet wird. */
  renaming: RenameTarget | null;
  /** Vorhaben-ID → aufgeklappt; fehlt ein Eintrag, entscheidet die Sidebar nach ihrem Standard. */
  expanded: Record<string, boolean>;
  /** Vorhaben-ID → alle Sessions gezeigt statt nur der zuletzt aktiven; fehlt ein Eintrag, kürzt die Sidebar. */
  showAllSessions: Record<string, boolean>;
  selectSession: (sessionId: string) => void;
  selectProject: (projectId: string) => void;
  showView: (view: SessionView) => void;
  showProjectView: (view: ProjectView) => void;
  selectImplementation: (implementationId: string, view?: ImplementationViewKind) => void;
  showImplementationView: (view: ImplementationViewKind) => void;
  openNewSession: () => void;
  openNewSessionWith: (prefill: NewSessionPrefill) => void;
  closeNewSession: () => void;
  openSettings: () => void;
  closeSettings: () => void;
  openLibrary: () => void;
  closeLibrary: () => void;
  openConsumptionCompare: () => void;
  closeConsumptionCompare: () => void;
  setCompareFilter: (filter: CompareFilter) => void;
  setExpanded: (projectId: string, value: boolean) => void;
  setShowAllSessions: (projectId: string, value: boolean) => void;
  startRename: (kind: RenameKind, id: string) => void;
  stopRename: () => void;
}

export const useSessionsStore = create<SessionsState>((set) => ({
  activeSessionId: null,
  activeView: 'chat',
  viewBySession: {},
  showNewSession: false,
  newSessionPrefill: null,
  showSettings: false,
  showLibrary: false,
  showConsumptionCompare: false,
  compareFilter: DEFAULT_COMPARE_FILTER,
  activeProjectId: null,
  showProjectOverview: false,
  showImplementation: false,
  projectView: 'overview',
  activeImplementationId: null,
  implementationView: 'flow',
  renaming: null,
  expanded: {},
  showAllSessions: {},
  selectSession: (sessionId: string): void => {
    set((state: SessionsState) => ({
      activeSessionId: sessionId,
      activeView: state.viewBySession[sessionId] ?? 'chat',
      showNewSession: false,
      showLibrary: false,
      showConsumptionCompare: false,
      showSettings: false,
      showProjectOverview: false,
      showImplementation: false,
    }));
  },
  selectProject: (projectId: string): void => {
    set({
      activeProjectId: projectId,
      showProjectOverview: true,
      showImplementation: false,
      projectView: 'overview',
      showNewSession: false,
      showLibrary: false,
      showConsumptionCompare: false,
      showSettings: false,
    });
  },
  showView: (view: SessionView): void => {
    set((state: SessionsState) => ({
      activeView: view,
      viewBySession:
        state.activeSessionId === null
          ? state.viewBySession
          : { ...state.viewBySession, [state.activeSessionId]: view },
    }));
  },
  showProjectView: (view: ProjectView): void => {
    set({ projectView: view });
  },
  selectImplementation: (implementationId: string, view: ImplementationViewKind = 'flow'): void => {
    set({
      activeImplementationId: implementationId,
      showImplementation: true,
      implementationView: view,
      showLibrary: false,
      showConsumptionCompare: false,
      showProjectOverview: false,
      showSettings: false,
      showNewSession: false,
    });
  },
  showImplementationView: (view: ImplementationViewKind): void => {
    set({ implementationView: view });
  },
  openNewSession: (): void => {
    set({
      showNewSession: true,
      newSessionPrefill: null,
      showLibrary: false,
      showConsumptionCompare: false,
      showSettings: false,
      showProjectOverview: false,
      showImplementation: false,
    });
  },
  openNewSessionWith: (prefill: NewSessionPrefill): void => {
    set({
      showNewSession: true,
      newSessionPrefill: prefill,
      showLibrary: false,
      showConsumptionCompare: false,
      showSettings: false,
      showProjectOverview: false,
      showImplementation: false,
    });
  },
  closeNewSession: (): void => {
    set({ showNewSession: false, newSessionPrefill: null });
  },
  openSettings: (): void => {
    set({
      showSettings: true,
      showLibrary: false,
      showConsumptionCompare: false,
      showNewSession: false,
      showProjectOverview: false,
      showImplementation: false,
    });
  },
  closeSettings: (): void => {
    set({ showSettings: false });
  },
  openLibrary: (): void => {
    set({
      showLibrary: true,
      showConsumptionCompare: false,
      showSettings: false,
      showNewSession: false,
      showProjectOverview: false,
      showImplementation: false,
    });
  },
  closeLibrary: (): void => {
    set({ showLibrary: false });
  },
  openConsumptionCompare: (): void => {
    set({
      showConsumptionCompare: true,
      showLibrary: false,
      showSettings: false,
      showNewSession: false,
      showProjectOverview: false,
      showImplementation: false,
    });
  },
  closeConsumptionCompare: (): void => {
    set({ showConsumptionCompare: false });
  },
  setCompareFilter: (filter: CompareFilter): void => {
    set({ compareFilter: filter });
  },
  setExpanded: (projectId: string, value: boolean): void => {
    set((state: SessionsState) => ({ expanded: { ...state.expanded, [projectId]: value } }));
  },
  setShowAllSessions: (projectId: string, value: boolean): void => {
    set((state: SessionsState) => ({
      showAllSessions: { ...state.showAllSessions, [projectId]: value },
    }));
  },
  startRename: (kind: RenameKind, id: string): void => {
    set({ renaming: { kind, id } });
  },
  stopRename: (): void => {
    set({ renaming: null });
  },
}));
