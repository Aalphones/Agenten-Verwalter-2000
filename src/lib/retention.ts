import { invoke } from '@tauri-apps/api/core';
import type { RetentionPreview } from '@/lib/bindings/RetentionPreview';

/** Wie viele archivierte Vorhaben (samt Sessions) der nächste Lauf bei einer Frist von `days` Tagen
 *  löschen würde. Ändert nichts und zählt unabhängig vom Schalter „Löschen nach Frist“.
 *  @throws {import('@/lib/bindings/CommandError').CommandError} `database` */
export function loadRetentionPreview(days: number): Promise<RetentionPreview> {
  return invoke<RetentionPreview>('retention_preview', { days });
}
