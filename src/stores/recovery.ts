import { create } from 'zustand';
import type { RecoveryNotice } from '@/lib/bindings/RecoveryNotice';

interface RecoveryState {
  /** Hinweis auf den letzten Neuaufbau der Anzeige; `null`, solange keiner vorliegt oder er ausgeblendet ist. */
  notice: RecoveryNotice | null;
  setNotice: (notice: RecoveryNotice) => void;
  dismiss: () => void;
}

export const useRecoveryStore = create<RecoveryState>((set) => ({
  notice: null,
  setNotice: (notice: RecoveryNotice): void => {
    set({ notice });
  },
  dismiss: (): void => {
    set({ notice: null });
  },
}));
