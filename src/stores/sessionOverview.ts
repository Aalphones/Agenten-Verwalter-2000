import { create } from 'zustand';

interface SessionOverviewState {
  /** `true`: das Sessions-Fenster an der Session-Kachel ist offen. */
  isPopoverOpen: boolean;
  closePopover: () => void;
  togglePopover: () => void;
}

export const useSessionOverviewStore = create<SessionOverviewState>((set) => ({
  isPopoverOpen: false,
  closePopover: (): void => {
    set({ isPopoverOpen: false });
  },
  togglePopover: (): void => {
    set((state) => ({ isPopoverOpen: !state.isPopoverOpen }));
  },
}));
