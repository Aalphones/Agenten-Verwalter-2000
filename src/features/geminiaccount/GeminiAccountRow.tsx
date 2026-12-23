import type { ReactElement } from 'react';
import { AccountRowView } from '@/features/account/AccountRowView';
import { useGeminiAccount } from '@/features/geminiaccount/useGeminiAccount';

const CLI_MISSING_TEXT = 'Antigravity CLI (agy) nicht gefunden';

interface GeminiAccountRowProps {
  /** `agy` liegt auf diesem Rechner; ohne es gibt es nichts anzumelden. */
  isInstalled: boolean;
}

export function GeminiAccountRow({ isInstalled }: GeminiAccountRowProps): ReactElement {
  const { status, login } = useGeminiAccount();
  return (
    <AccountRowView
      settingId="geminiAccount"
      errorPrefix="Gemini-Konto"
      loginHint="Im Anmeldefenster und im Browser fortfahren."
      unavailableText={isInstalled ? null : CLI_MISSING_TEXT}
      status={status}
      onLogin={login}
    />
  );
}
