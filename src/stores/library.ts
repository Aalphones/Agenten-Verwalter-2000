import { create } from 'zustand';
import type { DesignCandidate } from '@/lib/bindings/DesignCandidate';
import type { VaultDeleted } from '@/lib/bindings/VaultDeleted';
import type { VaultMirror } from '@/lib/bindings/VaultMirror';
import type { VaultText } from '@/lib/bindings/VaultText';
import type { VaultTree } from '@/lib/bindings/VaultTree';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultTreeFile } from '@/lib/bindings/VaultTreeFile';
import { readStoredDrafts, writeStoredDrafts } from '@/lib/libraryDrafts';
import type { LibraryDraft, LibraryDrafts } from '@/lib/libraryDrafts';

const DRAFT_WRITE_DEBOUNCE_MS = 300;

/** In schmaler Breite wechseln sich Baum und rechte Seite (Übersicht oder Datei) ab. */
export type LibraryPane = 'tree' | 'detail';

export type LibraryFileMode = 'edit' | 'preview';

/** Welche Vorschläge die Ansicht „Vorschläge“ listet. */
export type CandidateFilter = 'offen' | 'erledigt';

/** Der Stand der offenen Datei auf der Platte, wie er zuletzt gelesen oder gespeichert wurde. */
export type LibraryLoadedFile = Omit<VaultText, 'modifiedMs'>;

interface PathMessage {
  path: string;
  message: string;
}

/** Eine Datei samt ihrem Eintrag, die der Baum aus dem Index noch nicht kennt. */
export interface LibraryPendingFile {
  artifact: VaultTreeArtifact;
  file: VaultTreeFile;
}

/** Wie die Datei zuletzt auf die Platte kam. */
export type LibraryWriteOrigin = 'saved' | 'created' | 'restored';

interface LibraryDeletion {
  kind: 'deleted';
  deleted: VaultDeleted;
  /** Zum Wiedereinfügen in den Baum, bevor der Abgleich die Datei wieder kennt. */
  entry: LibraryPendingFile;
  /** Der mit gelöschte Entwurf; „Rückgängig“ holt ihn mit zurück. */
  draft: LibraryDraft | null;
  isRestoring: boolean;
  /** Was seither gescheitert ist; „Rückgängig“ bleibt dabei erreichbar. */
  error: string | null;
}

/** Die Leiste nach dem Löschen. `restoreBlocked`: am alten Ort liegt wieder eine Datei. */
export type LibraryRemoval =
  LibraryDeletion | { kind: 'restoreBlocked' } | { kind: 'deleteFailed'; message: string };

export interface LibrarySaved {
  path: string;
  origin: LibraryWriteOrigin;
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
  /** Zeile einer Überschrift, zu der die Vorschau der geöffneten Markdown-Datei rollen soll. */
  previewLine: number | null;
  pane: LibraryPane;
  /** Zeilenschlüssel des Baums → aufgeklappt; fehlt ein Eintrag, gilt `isLibraryExpanded`. */
  expanded: Record<string, boolean>;
  /** Text des Suchfelds. */
  filter: string;
  /** Offene Bitte um den Fokus im Suchfeld; bleibt stehen, bis das Feld sie erfüllt hat. */
  isFilterFocusPending: boolean;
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
  /** Angelegt oder zurückgeholt, bis der Baum aus dem Index sie nachliefert. */
  pendingNew: LibraryPendingFile[];
  /** Gelöscht, bis sie im Baum aus dem Index fehlen. */
  pendingDeleted: string[];
  /** In diesem Lauf angelegt und noch nie gespeichert: im Baum „· neu“. */
  createdPaths: string[];
  removal: LibraryRemoval | null;
  /** Alle Design-Vorschläge, neueste zuerst; offene mit ihrer Prüfung (`checks`). */
  candidates: DesignCandidate[];
  /** Satz zum letzten Fehlschlag beim Laden; `null`, solange der Stand stimmt. */
  candidatesError: string | null;
  /** Die Ansicht „Vorschläge“ ist rechts offen (nur ohne offene Datei). */
  candidatesOpen: boolean;
  candidateFilter: CandidateFilter;
  selectedCandidate: number | null;
  setCandidates: (candidates: DesignCandidate[]) => void;
  setCandidatesError: (message: string | null) => void;
  /** Ersetzt einen Vorschlag durch seinen neuen Stand. */
  replaceCandidate: (candidate: DesignCandidate) => void;
  showCandidates: () => void;
  setCandidateFilter: (filter: CandidateFilter) => void;
  selectCandidate: (id: number | null) => void;
  openLibraryFile: (path: string, line?: number) => void;
  clearOpenLine: () => void;
  /** Öffnet die Datei in der Vorschau und rollt zur Überschrift in `line`. */
  openLibrarySection: (path: string, line: number) => void;
  clearPreviewLine: () => void;
  showOverview: () => void;
  showTree: () => void;
  toggle: (key: string, isOpen: boolean) => void;
  expand: (keys: readonly string[]) => void;
  setFilter: (filter: string) => void;
  focusFilter: () => void;
  clearFilterFocus: () => void;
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
  /** Nimmt eine angelegte oder zurückgeholte Datei in den Baum und öffnet sie im Editor. */
  showArrivedFile: (
    entry: LibraryPendingFile,
    origin: Exclude<LibraryWriteOrigin, 'saved'>,
    mirror: VaultMirror,
  ) => void;
  /** Die Datei ist gelöscht: Entwurf und Baumzeile weg; war sie offen, zur Übersicht. */
  removeFile: (deleted: VaultDeleted, entry: LibraryPendingFile) => void;
  failDelete: (message: string) => void;
  startRestore: () => void;
  /** Diese drei Antworten gelten nur der Leiste, aus der zurückgeholt wurde. */
  finishRestore: (trashId: string) => void;
  blockRestore: (trashId: string) => void;
  failRestore: (trashId: string, message: string) => void;
  clearRemoval: () => void;
  /** Ein Baum aus dem Index ist da: was er schon richtig zeigt, ist nicht mehr nachzutragen. */
  reconcilePending: (tree: VaultTree) => void;
}

function deletionOf(removal: LibraryRemoval | null, trashId: string): LibraryDeletion | null {
  return removal?.kind === 'deleted' && removal.deleted.trashId === trashId ? removal : null;
}

function withoutPath(paths: readonly string[], path: string): string[] {
  return paths.filter((candidate: string) => candidate !== path);
}

function withoutPending(
  pending: readonly LibraryPendingFile[],
  path: string,
): LibraryPendingFile[] {
  return pending.filter((candidate: LibraryPendingFile) => candidate.file.path !== path);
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
  previewLine: null,
  pane: 'tree',
  expanded: {},
  filter: '',
  isFilterFocusPending: false,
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
  pendingNew: [],
  pendingDeleted: [],
  createdPaths: [],
  removal: null,
  candidates: [],
  candidatesError: null,
  candidatesOpen: false,
  candidateFilter: 'offen',
  selectedCandidate: null,
  setCandidates: (candidates: DesignCandidate[]): void => {
    set((state: LibraryState) => ({
      candidates,
      candidatesError: null,
      // Ein Vorschlag, den es nicht mehr gibt, bleibt nicht ausgewählt.
      selectedCandidate: candidates.some(
        (candidate: DesignCandidate) => candidate.id === state.selectedCandidate,
      )
        ? state.selectedCandidate
        : null,
    }));
  },
  setCandidatesError: (message: string | null): void => {
    set({ candidatesError: message });
  },
  replaceCandidate: (candidate: DesignCandidate): void => {
    set((state: LibraryState) => ({
      candidates: state.candidates.map((each: DesignCandidate) =>
        each.id === candidate.id ? candidate : each,
      ),
    }));
  },
  showCandidates: (): void => {
    set({ openPath: null, openLine: null, candidatesOpen: true, pane: 'detail' });
  },
  setCandidateFilter: (candidateFilter: CandidateFilter): void => {
    set({ candidateFilter, selectedCandidate: null });
  },
  selectCandidate: (selectedCandidate: number | null): void => {
    set({ selectedCandidate });
  },
  openLibraryFile: (path: string, line?: number): void => {
    set((state: LibraryState) => {
      const opened = {
        openPath: path,
        openLine: line ?? null,
        pane: 'detail' as const,
        candidatesOpen: false,
      };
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
  openLibrarySection: (path: string, line: number): void => {
    set((state: LibraryState) => {
      const opened = {
        openPath: path,
        openLine: null,
        previewLine: line,
        fileMode: 'preview' as const,
        pane: 'detail' as const,
        candidatesOpen: false,
      };
      if (state.openPath === path) {
        return opened;
      }
      return {
        ...opened,
        loadError: null,
        conflict: null,
        saveError: keptFor(state.saveError, path),
        lastSaved: keptFor(state.lastSaved, path),
        lastDiscarded: keptFor(state.lastDiscarded, path),
      };
    });
  },
  clearPreviewLine: (): void => {
    set({ previewLine: null });
  },
  showOverview: (): void => {
    set({ openPath: null, openLine: null, candidatesOpen: false, pane: 'detail' });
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
    set({ isFilterFocusPending: true, pane: 'tree' });
  },
  clearFilterFocus: (): void => {
    set({ isFilterFocusPending: false });
  },
  closeFile: (): void => {
    set({ openPath: null, openLine: null, candidatesOpen: false, pane: 'tree' });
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
        lastSaved: {
          path: file.path,
          origin: 'saved',
          savedAtMs: Date.now(),
          mirror,
          isMirrorRetried: false,
        },
        lastDiscarded: null,
        createdPaths: withoutPath(state.createdPaths, file.path),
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
  showArrivedFile: (
    entry: LibraryPendingFile,
    origin: Exclude<LibraryWriteOrigin, 'saved'>,
    mirror: VaultMirror,
  ): void => {
    set((state: LibraryState) => {
      const { path } = entry.file;
      const isCreated: boolean = origin === 'created';
      return {
        pendingNew: [...withoutPending(state.pendingNew, path), entry],
        pendingDeleted: withoutPath(state.pendingDeleted, path),
        createdPaths: isCreated ? [...state.createdPaths, path] : state.createdPaths,
        openPath: path,
        // Der Sprung in Zeile 1 gibt dem Editor einer neuen Datei den Fokus.
        openLine: isCreated ? 1 : null,
        candidatesOpen: false,
        pane: 'detail',
        fileMode: 'edit',
        loadError: null,
        conflict: null,
        saveError: null,
        lastDiscarded: null,
        lastSaved: { path, origin, savedAtMs: Date.now(), mirror, isMirrorRetried: false },
      };
    });
  },
  removeFile: (deleted: VaultDeleted, entry: LibraryPendingFile): void => {
    set((state: LibraryState) => {
      const { path } = deleted;
      const isOpen: boolean = state.openPath === path;
      return {
        removal: {
          kind: 'deleted',
          deleted,
          entry,
          draft: state.drafts[path] ?? null,
          isRestoring: false,
          error: null,
        },
        drafts: withoutDraft(state.drafts, path),
        pendingNew: withoutPending(state.pendingNew, path),
        pendingDeleted: [...withoutPath(state.pendingDeleted, path), path],
        createdPaths: withoutPath(state.createdPaths, path),
        openPath: isOpen ? null : state.openPath,
        openLine: isOpen ? null : state.openLine,
        loaded: state.loaded?.path === path ? null : state.loaded,
        lastSaved: state.lastSaved?.path === path ? null : state.lastSaved,
        lastDiscarded: state.lastDiscarded?.path === path ? null : state.lastDiscarded,
        saveError: state.saveError?.path === path ? null : state.saveError,
        conflict: state.conflict?.path === path ? null : state.conflict,
      };
    });
  },
  failDelete: (message: string): void => {
    set((state: LibraryState) => ({
      // „Rückgängig“ ist der einzige Weg zurück; ein späterer Fehlschlag verdrängt es nicht.
      removal:
        state.removal?.kind === 'deleted'
          ? { ...state.removal, error: message }
          : { kind: 'deleteFailed', message },
    }));
  },
  startRestore: (): void => {
    set((state: LibraryState) =>
      state.removal?.kind === 'deleted'
        ? { removal: { ...state.removal, isRestoring: true, error: null } }
        : {},
    );
  },
  finishRestore: (trashId: string): void => {
    set((state: LibraryState) => {
      const removal: LibraryDeletion | null = deletionOf(state.removal, trashId);
      if (removal === null) {
        return {};
      }
      const { deleted, draft } = removal;
      return {
        removal: null,
        drafts: draft === null ? state.drafts : { ...state.drafts, [deleted.path]: draft },
      };
    });
  },
  blockRestore: (trashId: string): void => {
    set((state: LibraryState) => {
      const removal: LibraryDeletion | null = deletionOf(state.removal, trashId);
      if (removal === null) {
        return {};
      }
      const { deleted, draft } = removal;
      // Ein Entwurf überschreibt nichts, beim Speichern fragt die Konfliktprüfung. Ein neuerer
      // Entwurf unter demselben Pfad bleibt.
      let drafts: LibraryDrafts = state.drafts;
      if (draft !== null && drafts[deleted.path] === undefined) {
        drafts = { ...drafts, [deleted.path]: draft };
      }
      return {
        removal: { kind: 'restoreBlocked' },
        pendingDeleted: withoutPath(state.pendingDeleted, deleted.path),
        drafts,
      };
    });
  },
  failRestore: (trashId: string, message: string): void => {
    set((state: LibraryState) => {
      const removal: LibraryDeletion | null = deletionOf(state.removal, trashId);
      return removal === null
        ? {}
        : { removal: { ...removal, isRestoring: false, error: message } };
    });
  },
  clearRemoval: (): void => {
    set({ removal: null });
  },
  reconcilePending: (tree: VaultTree): void => {
    set((state: LibraryState) => {
      if (state.pendingNew.length === 0 && state.pendingDeleted.length === 0) {
        return {};
      }
      const indexed = new Set<string>(
        tree.artifacts.flatMap((artifact: VaultTreeArtifact) =>
          artifact.files.map((file: VaultTreeFile) => file.path),
        ),
      );
      return {
        pendingNew: state.pendingNew.filter(
          (pending: LibraryPendingFile) => !indexed.has(pending.file.path),
        ),
        pendingDeleted: state.pendingDeleted.filter((path: string) => indexed.has(path)),
      };
    });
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
