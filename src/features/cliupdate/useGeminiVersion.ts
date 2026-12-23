import { loadGeminiVersion, onGeminiUpdateChanged, startGeminiUpdate } from '@/lib/geminiUpdate';
import type { GeminiVersionStatus } from '@/lib/bindings/GeminiVersionStatus';
import { useVersionStatus } from '@/features/cliupdate/useVersionStatus';
import type { VersionSource, VersionView } from '@/features/cliupdate/useVersionStatus';

const GEMINI_SOURCE: VersionSource<GeminiVersionStatus> = {
  name: 'Gemini',
  load: loadGeminiVersion,
  subscribe: onGeminiUpdateChanged,
  start: startGeminiUpdate,
};

/** Version der Antigravity CLI (`agy`). */
export function useGeminiVersion(): VersionView<GeminiVersionStatus> {
  return useVersionStatus(GEMINI_SOURCE);
}
