import { create } from 'zustand';

interface MemoryState {
  /** `true`, solange der User die Warnleiste ausgeblendet hat; sie kommt wieder, wenn die Stufe
   *  Rot verlassen und erneut erreicht wird. */
  isAlertHidden: boolean;
  hideAlert: () => void;
  /** Wird gerufen, sobald die Stufe nicht mehr Rot ist. */
  resetAlert: () => void;
}

export const useMemoryStore = create<MemoryState>((set) => ({
  isAlertHidden: false,
  hideAlert: (): void => {
    set({ isAlertHidden: true });
  },
  resetAlert: (): void => {
    set({ isAlertHidden: false });
  },
}));
