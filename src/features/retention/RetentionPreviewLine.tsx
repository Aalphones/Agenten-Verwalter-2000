import type { ReactElement } from 'react';
import { useRetentionPreview } from '@/features/retention/useRetentionPreview';
import './RetentionPreviewLine.css';

interface RetentionPreviewLineProps {
  /** Die gespeicherte Frist in Tagen. */
  days: number;
}

/** Sagt unter dem Frist-Regler, wie viele Vorhaben der nächste Lauf löscht. */
export function RetentionPreviewLine({ days }: RetentionPreviewLineProps): ReactElement | null {
  const { preview, error } = useRetentionPreview(days);

  if (error !== null) {
    return (
      <p className="retention-preview retention-preview--error" role="alert">
        {error}
      </p>
    );
  }
  if (preview === null) {
    return null;
  }
  if (preview.projects === 0) {
    return <p className="retention-preview">Der nächste Lauf löscht nichts.</p>;
  }
  const sessions = `${String(preview.sessions)} ${preview.sessions === 1 ? 'Session' : 'Sessions'}`;
  return (
    <p className="retention-preview retention-preview--warning">
      {`Der nächste Lauf löscht ${String(preview.projects)} Vorhaben mit ${sessions}.`}
    </p>
  );
}
