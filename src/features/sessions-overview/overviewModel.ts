import type { KnownPromptCacheState } from '@/features/promptcache/promptCacheState';
import { hasPromptCache, promptCacheState } from '@/features/promptcache/promptCacheState';
import { displayStatus } from '@/features/sessions/sessionStatus';
import type { DisplayStatus } from '@/features/sessions/sessionStatus';
import { UNKNOWN_PROJECT } from '@/features/sessions-overview/overviewTexts';
import type { SortKey } from '@/features/sessions-overview/overviewTexts';
import type { EndedSession } from '@/lib/bindings/EndedSession';
import type { MemoryDetails } from '@/lib/bindings/MemoryDetails';
import type { MemorySessionUsage } from '@/lib/bindings/MemorySessionUsage';
import type { ProjectSummary } from '@/lib/bindings/ProjectSummary';
import type { SessionCost } from '@/lib/bindings/SessionCost';
import type { SessionOverview } from '@/lib/bindings/SessionOverview';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import { groupColor } from '@/lib/groupColor';

const MS_PER_MINUTE = 60_000;
const PERCENT = 100;

/** Eine Session mit laufendem Agenten, mit allen Werten der Karte. */
export interface ActiveSession {
  id: string;
  name: string;
  projectId: string;
  summary: SessionSummary;
  status: DisplayStatus;
  /** „antwortet“, „wartet auf dich“, „ruht n Min“. */
  stateText: string;
  isResponding: boolean;
  /** Wert des Prozessbaums; `null`, solange keine Messung da ist. */
  ramBytes: number | null;
  contextPercent: number;
  /** `null` bei Codex und lokalen Sessions: der Core rechnet nur Claude. */
  usd: number | null;
  usdPerMin: number;
  quotaShare: number | null;
  cache: KnownPromptCacheState | null;
  runningMs: number;
  isBusy: boolean;
  isBackground: boolean;
}

/** Alle Sessions eines Vorhabens mit Summen für die Karte. */
export interface ProjectGroup {
  projectId: string;
  name: string;
  color: string;
  active: ActiveSession[];
  ended: EndedSession[];
  respondingCount: number;
  ramBytes: number;
  usd: number;
  usdPerMin: number;
  /** Summe der Anteile aktiver und beendeter Sessions; `null`, wenn keine einen hat. */
  share: number | null;
  maxContext: number;
}

export interface OverviewModel {
  groups: ProjectGroup[];
  activeCount: number;
  respondingCount: number;
  totalUsd: number;
  totalUsdPerMin: number;
}

/** Werte, nach denen die Karten sortiert werden. */
function activeValue(session: ActiveSession, key: SortKey): number {
  switch (key) {
    case 'ram':
      return session.ramBytes ?? 0;
    case 'cost':
      return session.usd ?? 0;
    case 'tempo':
      return session.usdPerMin;
    case 'context':
      return session.contextPercent;
  }
}

function groupValue(group: ProjectGroup, key: SortKey): number {
  switch (key) {
    case 'ram':
      return group.ramBytes;
    case 'cost':
      return group.usd;
    case 'tempo':
      return group.usdPerMin;
    case 'context':
      return group.maxContext;
  }
}

/** Beendete Sessions haben nur Kosten und Anteil; die anderen Schlüssel lassen sie gleichauf. */
function endedValue(session: EndedSession, key: SortKey): number {
  return key === 'cost' ? session.usd : 0;
}

export function sortActive(sessions: readonly ActiveSession[], key: SortKey): ActiveSession[] {
  return [...sessions].sort(
    (first: ActiveSession, second: ActiveSession) =>
      activeValue(second, key) - activeValue(first, key) || (second.usd ?? 0) - (first.usd ?? 0),
  );
}

export function sortEnded(sessions: readonly EndedSession[], key: SortKey): EndedSession[] {
  return [...sessions].sort(
    (first: EndedSession, second: EndedSession) =>
      endedValue(second, key) - endedValue(first, key) || second.usd - first.usd,
  );
}

export function sortGroups(groups: readonly ProjectGroup[], key: SortKey): ProjectGroup[] {
  return [...groups].sort(
    (first: ProjectGroup, second: ProjectGroup) =>
      groupValue(second, key) - groupValue(first, key) || second.usd - first.usd,
  );
}

function stateText(session: SessionSummary, now: number): string {
  if (session.status === 'running' || session.status === 'starting') {
    return 'antwortet';
  }
  if (session.status === 'waiting') {
    return 'wartet auf dich';
  }
  const minutes: number = Math.max(0, Math.round((now - session.lastActivityAt) / MS_PER_MINUTE));
  return `ruht ${String(minutes)} Min`;
}

/** Ids der Sessions mit laufendem Agenten: die der Kostenrechnung (nur Claude) und die der
 *  Prozessmessung (alle Betriebsarten). */
export function activeIds(
  overview: SessionOverview | null,
  details: MemoryDetails | null,
): Set<string> {
  const ids = new Set<string>();
  for (const cost of overview?.live ?? []) {
    ids.add(cost.sessionId);
  }
  for (const usage of details?.sessions ?? []) {
    ids.add(usage.sessionId);
  }
  return ids;
}

function buildActive(
  summary: SessionSummary,
  sessions: readonly SessionSummary[],
  cost: SessionCost | undefined,
  usage: MemorySessionUsage | undefined,
  now: number,
): ActiveSession {
  const status: DisplayStatus = displayStatus(summary, sessions);
  const cacheState = hasPromptCache(summary)
    ? promptCacheState(summary.promptCache, summary.model, now)
    : null;
  return {
    id: summary.id,
    name: summary.name,
    projectId: summary.projectId,
    summary,
    status,
    stateText: stateText(summary, now),
    isResponding: summary.status === 'running' || summary.status === 'starting',
    ramBytes: usage?.tree.bytes ?? null,
    contextPercent:
      summary.contextWindow > 0 ? (summary.contextUsed / summary.contextWindow) * PERCENT : 0,
    usd: cost?.usd ?? null,
    usdPerMin: cost?.usdPerMin ?? 0,
    quotaShare: cost?.quotaShare ?? null,
    cache: cacheState === null || cacheState.kind === 'unknown' ? null : cacheState,
    runningMs: summary.runningMs + (summary.runningSince === null ? 0 : now - summary.runningSince),
    isBusy: usage?.busy ?? summary.status === 'running',
    isBackground: usage?.background ?? false,
  };
}

/** Gruppiert aktive und beendete Sessions nach Vorhaben; Sortierung folgt in der Oberfläche. */
export function buildOverview(
  overview: SessionOverview,
  details: MemoryDetails | null,
  sessions: readonly SessionSummary[],
  projects: readonly ProjectSummary[],
): OverviewModel {
  const now: number = overview.computedAt;
  const costs = new Map<string, SessionCost>(overview.live.map((cost) => [cost.sessionId, cost]));
  const usages = new Map<string, MemorySessionUsage>(
    (details?.sessions ?? []).map((usage) => [usage.sessionId, usage]),
  );
  const ids: Set<string> = activeIds(overview, details);
  const active: ActiveSession[] = sessions
    .filter((summary: SessionSummary) => ids.has(summary.id))
    .map((summary: SessionSummary) =>
      buildActive(summary, sessions, costs.get(summary.id), usages.get(summary.id), now),
    );
  const groups = new Map<string, ProjectGroup>();
  function groupOf(projectId: string): ProjectGroup {
    const existing: ProjectGroup | undefined = groups.get(projectId);
    if (existing !== undefined) {
      return existing;
    }
    const created: ProjectGroup = {
      projectId,
      name:
        projects.find((project: ProjectSummary) => project.id === projectId)?.name ??
        UNKNOWN_PROJECT,
      color: groupColor(projectId),
      active: [],
      ended: [],
      respondingCount: 0,
      ramBytes: 0,
      usd: 0,
      usdPerMin: 0,
      share: null,
      maxContext: 0,
    };
    groups.set(projectId, created);
    return created;
  }
  for (const session of active) {
    const group: ProjectGroup = groupOf(session.projectId);
    group.active.push(session);
    group.respondingCount += session.isResponding ? 1 : 0;
    group.ramBytes += session.ramBytes ?? 0;
    group.usd += session.usd ?? 0;
    group.usdPerMin += session.usdPerMin;
    group.maxContext = Math.max(group.maxContext, session.contextPercent);
    group.share = addShare(group.share, session.quotaShare);
  }
  for (const ended of overview.ended) {
    if (ids.has(ended.sessionId)) {
      continue;
    }
    const group: ProjectGroup = groupOf(ended.projectId);
    group.ended.push(ended);
    group.usd += ended.usd;
    group.share = addShare(group.share, ended.quotaShare);
  }
  const list: ProjectGroup[] = [...groups.values()];
  return {
    groups: list,
    activeCount: active.length,
    respondingCount: active.filter((session: ActiveSession) => session.isResponding).length,
    totalUsd: list.reduce((sum: number, group: ProjectGroup) => sum + group.usd, 0),
    totalUsdPerMin: active.reduce(
      (sum: number, session: ActiveSession) => sum + session.usdPerMin,
      0,
    ),
  };
}

function addShare(current: number | null, value: number | null): number | null {
  if (value === null) {
    return current;
  }
  return (current ?? 0) + value;
}
