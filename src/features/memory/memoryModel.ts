import { formatClock } from '@/features/context/formatTokens';
import {
  OWNER_APP,
  OWNER_ORPHAN,
  OWNER_OTHERS,
  OWNER_REST,
  OWNER_REST_SHORT,
  UNKNOWN_SESSION,
  helperLabel,
  orphanMeta,
} from '@/features/memory/memoryTexts';
import { displayStatus } from '@/features/sessions/sessionStatus';
import type { DisplayStatus } from '@/features/sessions/sessionStatus';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { MemoryOrphan } from '@/lib/bindings/MemoryOrphan';
import type { MemoryProgram } from '@/lib/bindings/MemoryProgram';
import type { MemorySessionUsage } from '@/lib/bindings/MemorySessionUsage';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { groupColor } from '@/lib/groupColor';

/** Schlüssel des Eigentümers „Waisen“ beim Hervorheben. */
export const ORPHAN_OWNER = 'orphan';
const ORPHAN_COLOR = 'var(--color-status-waiting)';
const MS_PER_MINUTE = 60_000;
const UNKNOWN_PROJECT = 'Unbekanntes Vorhaben';

/** Eine Zeile der Session-Liste: ein Agent-Prozessbaum oder eine Waise. */
export interface ProcessRow {
  /** Stabil über Neuladen: Session-ID bzw. `orphan:<pid>`. */
  key: string;
  isOrphan: boolean;
  pid: number;
  startedAt: number | null;
  sessionId: string | null;
  name: string;
  meta: string;
  /** `null` bei Waisen (Warn-Symbol statt Zustandspunkt). */
  status: DisplayStatus | null;
  bytes: number;
  ownerKey: string;
  color: string;
  /** Rückfrage beim Beenden nötig: Antwort oder Hintergrund-Aufgabe läuft. */
  isBusy: boolean;
  isBackground: boolean;
}

/** Ein Abschnitt des Balkens „Wer belegt“. */
export interface OwnerSegment {
  key: string;
  label: string;
  legendLabel: string;
  bytes: number;
  color: string;
  isOrphan: boolean;
  /** Vorhaben und Waisen lassen sich per Klick hervorheben. */
  isInteractive: boolean;
}

export function buildRows(
  details: MemoryDetails,
  sessions: readonly SessionSummary[],
  projects: readonly ProjectSummary[],
): ProcessRow[] {
  const measuredAt: number = details.snapshot.measuredAt;
  const sessionRows: ProcessRow[] = details.sessions.map(
    (usage: MemorySessionUsage): ProcessRow => {
      const session: SessionSummary | undefined = sessions.find(
        (candidate: SessionSummary) => candidate.id === usage.sessionId,
      );
      const projectName: string =
        projects.find((project: ProjectSummary) => project.id === usage.projectId)?.name ??
        UNKNOWN_PROJECT;
      return {
        key: usage.sessionId,
        isOrphan: false,
        pid: usage.tree.pid,
        startedAt: null,
        sessionId: usage.sessionId,
        name: session?.name ?? UNKNOWN_SESSION,
        meta: sessionMeta(usage, session, projectName, measuredAt),
        status: session === undefined ? null : displayStatus(session, sessions),
        bytes: usage.tree.bytes,
        ownerKey: usage.projectId,
        color: groupColor(usage.projectId),
        isBusy: usage.busy,
        isBackground: usage.background,
      };
    },
  );
  const orphanRows: ProcessRow[] = details.orphans.map((orphan: MemoryOrphan): ProcessRow => ({
    key: `orphan:${String(orphan.pid)}`,
    isOrphan: true,
    pid: orphan.pid,
    startedAt: orphan.startedAt,
    sessionId: null,
    name: orphan.image,
    meta: [orphanMeta(formatClock(orphan.startedAt)), helpers(orphan.helpers)]
      .filter((part: string | null): part is string => part !== null)
      .join(' · '),
    status: null,
    bytes: orphan.bytes,
    ownerKey: ORPHAN_OWNER,
    color: ORPHAN_COLOR,
    isBusy: false,
    isBackground: false,
  }));
  return [...sessionRows, ...orphanRows].sort(
    (first: ProcessRow, second: ProcessRow) => second.bytes - first.bytes,
  );
}

function helpers(count: number): string | null {
  return count > 0 ? helperLabel(count) : null;
}

function sessionMeta(
  usage: MemorySessionUsage,
  session: SessionSummary | undefined,
  projectName: string,
  measuredAt: number,
): string {
  const parts: (string | null)[] = [
    projectName,
    session === undefined ? null : stateText(session, measuredAt),
    usage.background ? 'Hintergrund-Aufgabe' : null,
    helpers(usage.tree.helpers),
  ];
  return parts.filter((part: string | null): part is string => part !== null).join(' · ');
}

function stateText(session: SessionSummary, measuredAt: number): string {
  if (session.status === 'running' || session.status === 'starting') {
    return 'antwortet';
  }
  if (session.status === 'waiting') {
    return 'wartet auf dich';
  }
  const minutes: number = Math.max(
    0,
    Math.round((measuredAt - session.lastActivityAt) / MS_PER_MINUTE),
  );
  return `ruht ${String(minutes)} Min`;
}

/** Abschnitte des Balkens „Wer belegt“ in der Reihenfolge: Vorhaben (absteigend), Waisen,
 *  Verwalter-Fenster, andere Programme, Rest. Leere Abschnitte entfallen. */
export function buildOwners(
  details: MemoryDetails,
  rows: readonly ProcessRow[],
  projects: readonly ProjectSummary[],
): OwnerSegment[] {
  const byProject = new Map<string, number>();
  let orphanBytes = 0;
  for (const row of rows) {
    if (row.isOrphan) {
      orphanBytes += row.bytes;
    } else {
      byProject.set(row.ownerKey, (byProject.get(row.ownerKey) ?? 0) + row.bytes);
    }
  }
  const projectSegments: OwnerSegment[] = [...byProject.entries()]
    .sort((first, second) => second[1] - first[1])
    .map(([projectId, bytes]: [string, number]): OwnerSegment => {
      const name: string =
        projects.find((project: ProjectSummary) => project.id === projectId)?.name ??
        UNKNOWN_PROJECT;
      return {
        key: projectId,
        label: name,
        legendLabel: name,
        bytes,
        color: groupColor(projectId),
        isOrphan: false,
        isInteractive: true,
      };
    });
  const othersBytes: number = details.programs.reduce(
    (sum: number, program: MemoryProgram) => sum + program.bytes,
    0,
  );
  const segments: OwnerSegment[] = [
    ...projectSegments,
    {
      key: ORPHAN_OWNER,
      label: OWNER_ORPHAN,
      legendLabel: OWNER_ORPHAN,
      bytes: orphanBytes,
      color: ORPHAN_COLOR,
      isOrphan: true,
      isInteractive: true,
    },
    fixedSegment('app', OWNER_APP, OWNER_APP, details.app.bytes, 'var(--color-memory-app)'),
    fixedSegment('others', OWNER_OTHERS, OWNER_OTHERS, othersBytes, 'var(--color-group-other)'),
    fixedSegment(
      'rest',
      OWNER_REST,
      OWNER_REST_SHORT,
      details.restBytes,
      'var(--color-memory-rest)',
    ),
  ];
  return segments.filter((segment: OwnerSegment) => segment.bytes > 0);
}

function fixedSegment(
  key: string,
  label: string,
  legendLabel: string,
  bytes: number,
  color: string,
): OwnerSegment {
  return { key, label, legendLabel, bytes, color, isOrphan: false, isInteractive: false };
}
