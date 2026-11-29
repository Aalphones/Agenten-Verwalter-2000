import { useEffect, useState } from 'react';
import type { RetentionPreview } from '@/lib/bindings/RetentionPreview';
import { loadRetentionPreview } from '@/lib/retention';
import { useActionError } from '@/lib/useActionError';

interface LoadedPreview {
  days: number;
  preview: RetentionPreview;
}

interface RetentionPreviewState {
  /** `null`, solange die Zahlen zu `days` laden oder nicht ladbar sind. */
  preview: RetentionPreview | null;
  error: string | null;
}

/** Was der nächste Lauf bei der gespeicherten Frist `days` löschen würde. */
export function useRetentionPreview(days: number): RetentionPreviewState {
  const [loaded, setLoaded] = useState<LoadedPreview | null>(null);
  const { error, run } = useActionError(String(days));

  useEffect(() => {
    // Eine späte Antwort zu einer alten Frist darf die neue nicht überschreiben.
    const controller = new AbortController();
    run(async (): Promise<void> => {
      const preview: RetentionPreview = await loadRetentionPreview(days);
      if (!controller.signal.aborted) {
        setLoaded({ days, preview });
      }
    }, 'Vorschau fehlgeschlagen');
    return (): void => {
      controller.abort();
    };
  }, [days, run]);

  return { preview: loaded !== null && loaded.days === days ? loaded.preview : null, error };
}
