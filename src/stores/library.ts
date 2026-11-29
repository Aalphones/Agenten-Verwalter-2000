import { create } from 'zustand';
import type { VaultMirror } from '@/lib/bindings/VaultMirror';
import type { VaultText } from '@/lib/bindings/VaultText';
import { readStoredDrafts, writeStoredDrafts } from '@/lib/libraryDrafts';
import type { LibraryDraft, LibraryDrafts } from '@/lib/libraryDrafts';

const DRAFT_WRITE_DEBOUNCE_MS = 300;

/** In schmaler Breite wechseln sich Baum und rechte Seite (Übersicht oder Datei) ab. */
export type LibraryPane = 'tree' | 'detail';

export type LibraryFileMode = 'edit' | 'preview';

/** Der Stand der offenen Datei auf der Platte, wie er zuletzt gelesen oder gespeichert wurde. */
export type LibraryLoadedFile = Omit<VaultText, 'modifiedMs'>;

interface PathMessage {
  path: string;
  message: string;
}

export interface LibrarySaved {
  path: string;
  savedAtMs: number;
  mirror: VaultMirror;
  /** „Erneut spiegeln“ wurde nach einem gescheiterten Spiegeln gedrückt. */
  isMirrorRetried: boolean;
}

interface LibraryDiscarded {
  path: string;
  draft: LibraryDraft;
}

interface LibraryConflict {
  path: string;
  /** Änderungszeit auf der Platte; `0`, wenn es die Datei nicht mehr gibt. */
  modifiedMs: number;
}

interface LibraryState {
  /** Die offene Datei, Pfad relativ zur Bibliothek; `null` = Übersicht. */
  openPath: string | null;
  /** Zeile der Fundstelle, wenn die Datei über einen Inhaltstreffer geöffnet wurde. */
  openLine: number | null;
  pane: LibraryPane;
  /** Zeilenschlüssel des Baums → aufgeklappt; fehlt ein Eintrag, gilt `isLibraryExpanded`. */
  expanded: Record<string, boolean>;
  /** Text des Suchfelds. */
  filter: string;
  /** Zählt jede Bitte um den Fokus im Suchfeld. */
  focusFilterTick: number;
  fileMode: LibraryFileMode;
  /** Ungespeicherte Fassungen; sie überleben den Neustart der App. */
  drafts: LibraryDrafts;
  isDraftStoreFailing: boolean;
  loaded: LibraryLoadedFile | null;
  loadError: PathMessage | null;
  /** Zählt jeden Austausch des Editor-Inhalts von außen; Tippen und Speichern zählen nicht. */
  contentVersion: number;
  savingPath: string | null;
  saveError: PathMessage | null;
  conflict: LibraryConflict | null;
  lastSaved: LibrarySaved | null;
  lastDiscarded: LibraryDiscarded | null;
  openLibraryFile: (path: string, line?: number) => void;
  clearOpenLine: () => void;
  showOverview: () => void;
  showTree: () => void;
  toggle: (key: string, isOpen: boolean) => void;
  expand: (keys: readonly string[]) => void;
  setFilter: (filter: string) => void;
  focusFilter: () => void;
  closeFile: () => void;
  setFileMode: (fileMode: LibraryFileMode) => void;
  /** Der Editor-Inhalt hat sich durch den Benutzer geändert. */
  editText: (path: string, text: string) => void;
  /** Ein Lesen von der Platte ist zurück. */
  receiveFile: (file: LibraryLoadedFile) => void;
  failLoad: (path: string, message: string) => void;
  /** Wirft den Entwurf weg; `restoreDiscarded` holt ihn zurück. */
  discardDraft: (path: string) => void;
  restoreDiscarded: () => void;
  startSave: (path: string) => void;
  /** `file` ist der gespeicherte Stand. Was während des Speicherns getippt wurde, bleibt Entwurf. */
  finishSave: (file: LibraryLoadedFile, mirror: VaultMirror) => void;
  failSave: (path: string, message: string) => void;
  reportConflict: (path: string, modifiedMs: number) => void;
  closeConflict: () => void;
  retryMirror: () => void;
}

function withoutDraft(drafts: LibraryDrafts, path: string): LibraryDrafts {
  return Object.fromEntries(
    Object.entries(drafts).filter(([draftPath]: [string, LibraryDraft]) => draftPath !== path),
  );
}

/** Was nur zur Datei `path` gehört und beim Öffnen einer anderen verfällt. */
function keptFor<Value extends { path: string }>(value: Value | null, path: string): Value | null {
  return value?.path === path ? value : null;
}

export const useLibraryStore = create<LibraryState>((set) => ({
  openPath: null,
  openLine: null,
  pane: 'tree',
  expanded: {},
  filter: '',
  focusFilterTick: 0,
  fileMode: 'edit',
  drafts: readStoredDrafts(),
  isDraftStoreFailing: false,
  loaded: null,
  loadError: null,
  contentVersion: 0,
  savingPath: null,
  saveError: null,
  conflict: null,
  lastSaved: null,
  lastDiscarded: null,
  openLibraryFile: (path: string, line?: number): void => {
    set((state: LibraryState) => {
      const opened = { openPath: path, openLine: line ?? null, pane: 'detail' as const };
      // Eine Fundstelle zeigt nur der Editor.
      const fileMode: LibraryFileMode = line === undefined ? state.fileMode : 'edit';
      if (state.openPath === path) {
        return { ...opened, fileMode };
      }
      return {
        ...opened,
        fileMode: 'edit',
        loadError: null,
        conflict: null,
        saveError: keptFor(state.saveError, path),
        lastSaved: keptFor(state.lastSaved, path),
        lastDiscarded: keptFor(state.lastDiscarded, path),
      };
    });
  },
  clearOpenLine: (): void => {
    set({ openLine: null });
  },
  showOverview: (): void => {
    set({ openPath: null, openLine: null, pane: 'detail' });
  },
  showTree: (): void => {
    set({ pane: 'tree' });
  },
  toggle: (key: string, isOpen: boolean): void => {
    set((state: LibraryState) => ({ expanded: { ...state.expanded, [key]: isOpen } }));
  },
  expand: (keys: readonly string[]): void => {
    set((state: LibraryState) => ({
      expanded: {
        ...state.expanded,
        ...Object.fromEntries(keys.map((key: string): [string, boolean] => [key, true])),
      },
    }));
  },
  setFilter: (filter: string): void => {
    set({ filter });
  },
  focusFilter: (): void => {
    set((state: LibraryState) => ({
      focusFilterTick: state.focusFilterTick + 1,
      pane: 'tree',
    }));
  },
  closeFile: (): void => {
    set({ openPath: null, openLine: null, pane: 'tree' });
  },
  setFileMode: (fileMode: LibraryFileMode): void => {
    set({ fileMode });
  },
  editText: (path: string, text: string): void => {
    set((state: LibraryState) => {
      const loaded: LibraryLoadedFile | null = keptFor(state.loaded, path);
      const base: LibraryDraft | undefined =
        state.drafts[path] ??
        (loaded === null
          ? undefined
          : {
              text: loaded.text,
              baseHash: loaded.hash,
              lineEnding: loaded.lineEnding,
              bom: loaded.bom,
            });
      if (base === undefined) {
        return {};
      }
      const drafts: LibraryDrafts =
        loaded?.text === text
          ? withoutDraft(state.drafts, path)
          : { ...state.drafts, [path]: { ...base, text } };
      // Wer nach dem Verwerfen weitertippt, soll das Neue nicht durch „Rückgängig“ verlieren.
      return { drafts, lastDiscarded: null };
    });
  },
  receiveFile: (file: LibraryLoadedFile): void => {
    set((state: LibraryState) => {
      const draft: LibraryDraft | undefined = state.drafts[file.path];
      const previous: LibraryLoadedFile | null = keptFor(state.loaded, file.path);
      const isReplaced: boolean =
        draft === undefined && previous !== null && previous.text !== file.text;
      return {
        loaded: file,
        loadError: null,
        drafts: draft?.text === file.text ? withoutDraft(state.drafts, file.path) : state.drafts,
        contentVersion: isReplaced ? state.contentVersion + 1 : state.contentVersion,
      };
    });
  },
  failLoad: (path: string, message: string): void => {
    set((state: LibraryState) => ({
      loadError: { path, message },
      loaded: state.loaded?.path === path ? null : state.loaded,
    }));
  },
  discardDraft: (path: string): void => {
    set((state: LibraryState) => {
      const draft: LibraryDraft | undefined = state.drafts[path];
      if (draft === undefined) {
        return {};
      }
      return {
        drafts: withoutDraft(state.drafts, path),
        lastDiscarded: { path, draft },
        lastSaved: null,
        saveError: null,
        conflict: null,
        contentVersion: state.contentVersion + 1,
      };
    });
  },
  restoreDiscarded: (): void => {
    set((state: LibraryState) => {
      if (state.lastDiscarded === null) {
        return {};
      }
      const { path, draft } = state.lastDiscarded;
      return {
        drafts: { ...state.drafts, [path]: draft },
        lastDiscarded: null,
        contentVersion: state.contentVersion + 1,
      };
    });
  },
  startSave: (path: string): void => {
    set({ savingPath: path, saveError: null, conflict: null });
  },
  finishSave: (file: LibraryLoadedFile, mirror: VaultMirror): void => {
    set((state: LibraryState) => {
      const draft: LibraryDraft | undefined = state.drafts[file.path];
      let drafts: LibraryDrafts = state.drafts;
      if (draft?.text === file.text) {
        drafts = withoutDraft(drafts, file.path);
      } else if (draft !== undefined) {
        drafts = { ...drafts, [file.path]: { ...draft, baseHash: file.hash } };
      }
      return {
        drafts,
        savingPath: null,
        loaded: state.openPath === file.path ? file : state.loaded,
        lastSaved: { path: file.path, savedAtMs: Date.now(), mirror, isMirrorRetried: false },
        lastDiscarded: null,
      };
    });
  },
  failSave: (path: string, message: string): void => {
    set({ savingPath: null, saveError: { path, message } });
  },
  reportConflict: (path: string, modifiedMs: number): void => {
    set({ savingPath: null, conflict: { path, modifiedMs } });
  },
  closeConflict: (): void => {
    set({ conflict: null });
  },
  retryMirror: (): void => {
    set((state: LibraryState) => ({
      lastSaved: state.lastSaved === null ? null : { ...state.lastSaved, isMirrorRetried: true },
    }));
  },
}));

let draftWriteTimer: number | null = null;

function writeDraftsNow(): void {
  if (draftWriteTimer !== null) {
    window.clearTimeout(draftWriteTimer);
    draftWriteTimer = null;
  }
  const isWritten: boolean = writeStoredDrafts(useLibraryStore.getState().drafts);
  if (useLibraryStore.getState().isDraftStoreFailing === isWritten) {
    useLibraryStore.setState({ isDraftStoreFailing: !isWritten });
  }
}

// Tippen wird entprellt gemerkt. Ein weggefallener Entwurf sofort: sonst stünde er nach einem
// schnellen Beenden wieder da, obwohl er gespeichert oder verworfen ist.
useLibraryStore.subscribe((state: LibraryState, previous: LibraryState) => {
  if (state.drafts === previous.drafts) {
    return;
  }
  const hasRemoved: boolean = Object.keys(previous.drafts).some(
    (path: string) => state.drafts[path] === undefined,
  );
  if (hasRemoved) {
    writeDraftsNow();
    return;
  }
  if (draftWriteTimer !== null) {
    window.clearTimeout(draftWriteTimer);
  }
  draftWriteTimer = window.setTimeout(writeDraftsNow, DRAFT_WRITE_DEBOUNCE_MS);
});

window.addEventListener('beforeunload', () => {
  if (draftWriteTimer !== null) {
    writeDraftsNow();
  }
});
