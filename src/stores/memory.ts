import { create } from 'zustand';

interface MemoryState {
  /** `true`, solange der User die Warnleiste ausgeblendet hat; sie kommt wieder, wenn die Stufe
   *  Rot verlassen und erneut erreicht wird. */
  isAlertHidden: boolean;
  /** `true`: das Speicher-Fenster an der Speicher-Kachel ist offen. */
  isPopoverOpen: boolean;
  hideAlert: () => void;
  /** Wird gerufen, sobald die Stufe nicht mehr Rot ist. */
  resetAlert: () => void;
  openPopover: () => void;
  closePopover: () => void;
  togglePopover: () => void;
}

export const useMemoryStore = create<MemoryState>((set) => ({
  isAlertHidden: false,
  isPopoverOpen: false,
  hideAlert: (): void => {
    set({ isAlertHidden: true });
  },
  resetAlert: (): void => {
    set({ isAlertHidden: false });
  },
  openPopover: (): void => {
    set({ isPopoverOpen: true });
  },
  closePopover: (): void => {
    set({ isPopoverOpen: false });
  },
  togglePopover: (): void => {
    set((state) => ({ isPopoverOpen: !state.isPopoverOpen }));
  },
}));
