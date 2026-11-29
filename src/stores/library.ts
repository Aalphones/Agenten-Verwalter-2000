import { create } from 'zustand';

/** In schmaler Breite wechseln sich Baum und rechte Seite (Übersicht oder Datei) ab. */
export type LibraryPane = 'tree' | 'detail';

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
  openLibraryFile: (path: string, line?: number) => void;
  showOverview: () => void;
  showTree: () => void;
  toggle: (key: string, isOpen: boolean) => void;
  expand: (keys: readonly string[]) => void;
  setFilter: (filter: string) => void;
  focusFilter: () => void;
  closeFile: () => void;
}

export const useLibraryStore = create<LibraryState>((set) => ({
  openPath: null,
  openLine: null,
  pane: 'tree',
  expanded: {},
  filter: '',
  focusFilterTick: 0,
  openLibraryFile: (path: string, line?: number): void => {
    set({ openPath: path, openLine: line ?? null, pane: 'detail' });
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
}));
