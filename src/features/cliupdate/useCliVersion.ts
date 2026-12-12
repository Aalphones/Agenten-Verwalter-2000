import { loadCliVersion, onCliUpdateChanged, startCliUpdate } from '@/lib/cliUpdate';
import type { CliVersionStatus } from '@/lib/bindings/CliVersionStatus';
import { useVersionStatus } from '@/features/cliupdate/useVersionStatus';
import type { VersionSource, VersionView } from '@/features/cliupdate/useVersionStatus';

const CLAUDE_SOURCE: VersionSource<CliVersionStatus> = {
  name: 'Claude-Kommandozeile',
  load: loadCliVersion,
  subscribe: onCliUpdateChanged,
  start: startCliUpdate,
};

/** Version der Claude-Kommandozeile. */
export function useCliVersion(): VersionView<CliVersionStatus> {
  return useVersionStatus(CLAUDE_SOURCE);
}
