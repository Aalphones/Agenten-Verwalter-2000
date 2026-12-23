import type { ReactElement } from 'react';
import { useGeminiVersion } from '@/features/cliupdate/useGeminiVersion';
import { VersionRowView } from '@/features/cliupdate/VersionRowView';

export function GeminiVersionRow(): ReactElement {
  const version = useGeminiVersion();
  return (
    <VersionRowView
      settingId="geminiVersion"
      version={version}
      updatingHint="agy lädt die neue Version — das kann eine Minute dauern."
    />
  );
}
