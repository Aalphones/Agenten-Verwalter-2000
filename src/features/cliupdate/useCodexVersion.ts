import { loadCodexVersion, onCodexUpdateChanged, startCodexUpdate } from '@/lib/codexUpdate';
import type { CodexVersionStatus } from '@/lib/bindings/CodexVersionStatus';
import { useVersionStatus } from '@/features/cliupdate/useVersionStatus';
import type { VersionSource, VersionView } from '@/features/cliupdate/useVersionStatus';

const CODEX_SOURCE: VersionSource<CodexVersionStatus> = {
  name: 'Codex',
  load: loadCodexVersion,
  subscribe: onCodexUpdateChanged,
  start: startCodexUpdate,
};

/** Version der Codex-Erweiterung in VS Code. */
export function useCodexVersion(): VersionView<CodexVersionStatus> {
  return useVersionStatus(CODEX_SOURCE);
}
