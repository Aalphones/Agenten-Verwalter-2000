import { invoke } from '@tauri-apps/api/core';
import type { RecoveryNotice } from '@/lib/bindings/RecoveryNotice';

/** Der Hinweis auf einen Neuaufbau der Anzeige; der Kern liefert ihn genau einmal. */
export function takeRecoveryNotice(): Promise<RecoveryNotice | null> {
  return invoke<RecoveryNotice | null>('recovery_take_notice');
}
