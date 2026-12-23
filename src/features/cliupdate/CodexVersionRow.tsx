import type { ReactElement } from 'react';
import { useCodexVersion } from '@/features/cliupdate/useCodexVersion';
import { VersionRowView } from '@/features/cliupdate/VersionRowView';

export function CodexVersionRow(): ReactElement {
  const version = useCodexVersion();
  return (
    <VersionRowView
      settingId="codexVersion"
      version={version}
      updatingHint="VS Code installiert die Erweiterung — das kann eine Minute dauern."
    />
  );
}
