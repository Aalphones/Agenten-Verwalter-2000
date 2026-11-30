import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { UsageOverview } from '@/lib/bindings/UsageOverview';
import type { UsageProvider } from '@/lib/bindings/UsageProvider';

const USAGE_CHANGED_EVENT = 'usage://changed';

/** Die Zwischenspeicher der Kontingente, sofort. */
export function loadUsage(): Promise<UsageOverview> {
  return invoke<UsageOverview>('usage_load');
}

/** Startet einen Abruf von `provider` im Hintergrund; das Ergebnis kommt über `usage://changed` und
 *  `loadUsage`. Ohne `force` tut der Core innerhalb von 30 s nach dem letzten Start nichts. */
export async function refreshUsage(
  force: boolean,
  provider: UsageProvider = 'claude',
): Promise<void> {
  await invoke('usage_refresh', { force, provider });
}

/** Meldet, wenn ein Abruf beginnt oder endet oder Codex hinzukommt oder wegfällt; danach
 *  `loadUsage` neu laden. */
export function onUsageChanged(callback: () => void): Promise<UnlistenFn> {
  return listen(USAGE_CHANGED_EVENT, (): void => {
    callback();
  });
}
