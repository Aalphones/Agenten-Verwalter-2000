import { useEffect, useState } from 'react';
import type { ReactElement } from 'react';
import { useNow } from '@/features/background/useNow';
import { formatElapsed } from '@/features/skins/statusText';
import type { CloudActivity } from '@/lib/bindings/CloudActivity';
import type { CloudPhase } from '@/lib/bindings/CloudPhase';
import { getSessionLog } from '@/lib/sessions';
import './CloudActivityLine.css';

const LABEL: Record<CloudPhase, string> = {
  queued: 'In Warteschlange',
  catalog: 'Prüft Modellkatalog',
  waiting: 'Wartet auf erste Antwort',
  receiving: 'Empfängt Antwort',
  tool: 'Führt Werkzeug aus',
  backoff: 'Wartet vor erneutem Versuch',
  rateLimit: 'Wartet auf Rate-Limit',
  interrupted: 'Verbindung unterbrochen',
};

interface CloudActivityLineProps {
  activity: CloudActivity;
  sessionId: string;
}

export function CloudActivityLine({ activity, sessionId }: CloudActivityLineProps): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [log, setLog] = useState<string | null>(null);
  const now = useNow(activity.phase !== 'interrupted');
  const elapsed = Math.max(0, Math.floor((now - activity.startedAt) / 1000));
  const isPending = activity.phase === 'waiting' || activity.phase === 'receiving';
  const cost =
    activity.billedUsd === null ? null : `${activity.billedUsd.replace('.', ',')} USD verbucht`;
  const attempt =
    activity.attempt === null
      ? null
      : `Versuch ${String(activity.attempt)}/${String(activity.maxAttempts)}`;

  useEffect(() => {
    if (!isOpen) return;
    let active = true;
    void getSessionLog(sessionId)
      .then((lines): void => {
        if (active) {
          setLog(
            lines.filter((line) => line.startsWith('Cloud · ')).join('\n') ||
              'Noch keine Cloud-Diagnosen.',
          );
        }
      })
      .catch((): void => {
        if (active) setLog('Cloud-Protokoll konnte nicht geladen werden.');
      });
    return (): void => {
      active = false;
    };
  }, [isOpen, sessionId, activity.startedAt]);

  return (
    <div className="cloud-activity">
      <div className="cloud-activity__status">
        <strong role="status">
          {activity.provider} · {LABEL[activity.phase]}
        </strong>
        <span>{activity.model}</span>
        <span>{timing(activity, elapsed)}</span>
        {attempt !== null && <span>{attempt}</span>}
        {cost !== null && <span>{cost}</span>}
        {(isPending || activity.phase === 'interrupted') && <span>Aktueller Aufruf offen</span>}
      </div>
      <details
        onToggle={(event): void => {
          setIsOpen(event.currentTarget.open);
        }}
      >
        <summary>Cloud-Protokoll</summary>
        <pre>{log ?? 'Lädt …'}</pre>
      </details>
    </div>
  );
}

function timing(activity: CloudActivity, elapsed: number): string {
  const timeout = activity.timeoutSeconds;
  if (timeout === null) return formatElapsed(elapsed);
  if (activity.phase === 'receiving')
    return `${formatElapsed(elapsed)} · ${formatElapsed(timeout)} ohne Daten erlaubt`;
  if (activity.phase === 'backoff' || activity.phase === 'rateLimit')
    return `Noch ${formatElapsed(Math.max(0, timeout - elapsed))}`;
  return `${formatElapsed(elapsed)} / ${formatElapsed(timeout)}`;
}
