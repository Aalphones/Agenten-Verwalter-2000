import { useAccountSource, type AccountSource } from '@/features/account/useAccount';
import type { AccountStatus } from '@/lib/bindings/AccountStatus';
import {
  loadGeminiAccount,
  onGeminiAccountChanged,
  startGeminiAccountLogin,
} from '@/lib/geminiAccount';

const GEMINI_SOURCE: AccountSource = {
  load: loadGeminiAccount,
  startLogin: startGeminiAccountLogin,
  onChanged: onGeminiAccountChanged,
};

interface GeminiAccountView {
  /** `null`, bis der erste Lesevorgang zurück ist. */
  status: AccountStatus | null;
  isLoading: boolean;
  login: () => void;
}

/** Das Google-Konto von `agy`: beim Einhängen gelesen, bei jedem `gemini-account://changed` neu. */
export function useGeminiAccount(): GeminiAccountView {
  return useAccountSource(GEMINI_SOURCE);
}
