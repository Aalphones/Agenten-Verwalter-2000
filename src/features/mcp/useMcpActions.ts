import { useRef, useState } from 'react';
import type { McpProbeResult } from '@/lib/bindings/McpProbeResult';
import { commandErrorText } from '@/lib/errors';
import {
  cancelMcpLogin,
  inspectMcpServer,
  loginClaudeMcpServer,
  loginMcpServer,
  logoutMcpServer,
  reconnectMcpServer,
} from '@/lib/mcp';

export interface McpActionTarget {
  key: string;
  sourceId: string;
  name: string;
}

interface McpProbeSnapshot {
  result: McpProbeResult;
  checkedAt: number;
}

export interface McpRowActivity {
  pending: 'login' | 'logout' | 'claudeLogin' | 'probe' | null;
  probe: McpProbeSnapshot | null;
  hasUsedOauth: boolean;
  notice: string | null;
  error: string | null;
}

export interface McpActions {
  activity: ReadonlyMap<string, McpRowActivity>;
  canStartLogin: boolean;
  login: (target: McpActionTarget) => Promise<void>;
  cancelLogin: () => void;
  logout: (target: McpActionTarget) => Promise<void>;
  claudeLogin: (target: McpActionTarget) => Promise<void>;
  refreshTools: (target: McpActionTarget, reconnectAgent: boolean) => Promise<void>;
  clearActivity: (key: string) => void;
}

const EMPTY_ACTIVITY: McpRowActivity = {
  pending: null,
  probe: null,
  hasUsedOauth: false,
  notice: null,
  error: null,
};

/** Kurzlebiger Stand pro Dialog und Konfigurationseintrag. */
export function useMcpActions(sessionId: string, reloadConfig: () => Promise<void>): McpActions {
  const [activity, setActivity] = useState<ReadonlyMap<string, McpRowActivity>>(() => new Map());
  const [loginKey, setLoginKey] = useState<string | null>(null);
  const pendingKeys = useRef(new Set<string>());
  const activeLogin = useRef<string | null>(null);

  function update(key: string, change: Partial<McpRowActivity>): void {
    setActivity((current: ReadonlyMap<string, McpRowActivity>) => {
      const next = new Map(current);
      next.set(key, { ...(current.get(key) ?? EMPTY_ACTIVITY), ...change });
      return next;
    });
  }

  function clearActivity(key: string): void {
    setActivity((current: ReadonlyMap<string, McpRowActivity>) => {
      const next = new Map(current);
      next.delete(key);
      return next;
    });
  }

  async function run(
    target: McpActionTarget,
    pending: NonNullable<McpRowActivity['pending']>,
    action: () => Promise<void>,
  ): Promise<void> {
    if (pendingKeys.current.has(target.key)) {
      return;
    }
    pendingKeys.current.add(target.key);
    update(target.key, { pending, notice: null, error: null });
    try {
      await action();
    } catch (reason: unknown) {
      update(target.key, { error: commandErrorText(reason) });
    } finally {
      pendingKeys.current.delete(target.key);
      update(target.key, { pending: null });
    }
  }

  async function login(target: McpActionTarget): Promise<void> {
    if (activeLogin.current !== null || pendingKeys.current.has(target.key)) {
      return;
    }
    activeLogin.current = target.key;
    setLoginKey(target.key);
    try {
      await run(target, 'login', async () => {
        await loginMcpServer(sessionId, target.sourceId, target.name);
        update(target.key, { probe: null, hasUsedOauth: true });
        await reloadConfig();
      });
    } finally {
      activeLogin.current = null;
      setLoginKey(null);
    }
  }

  function cancelLogin(): void {
    const key: string | null = activeLogin.current;
    if (key !== null) {
      void cancelMcpLogin().catch((reason: unknown) => {
        update(key, { error: commandErrorText(reason) });
      });
    }
  }

  function logout(target: McpActionTarget): Promise<void> {
    return run(target, 'logout', async () => {
      const result = await logoutMcpServer(sessionId, target.sourceId, target.name);
      update(target.key, {
        probe: null,
        notice:
          result === 'localOnly'
            ? 'Nur lokal abgemeldet – der Server kennt keinen Widerruf.'
            : 'Abgemeldet.',
      });
      await reloadConfig();
    });
  }

  function claudeLogin(target: McpActionTarget): Promise<void> {
    return run(target, 'claudeLogin', async () => {
      await loginClaudeMcpServer(sessionId, target.sourceId, target.name);
      update(target.key, { notice: 'Claude-Anmeldung gestartet.' });
    });
  }

  function refreshTools(target: McpActionTarget, reconnectAgent: boolean): Promise<void> {
    return run(target, 'probe', async () => {
      const result: McpProbeResult = await inspectMcpServer(
        sessionId,
        target.sourceId,
        target.name,
      );
      update(target.key, { probe: { result, checkedAt: Date.now() } });
      if (reconnectAgent) {
        await reconnectMcpServer(sessionId, target.name);
      }
    });
  }

  return {
    activity,
    canStartLogin: loginKey === null,
    login,
    cancelLogin,
    logout,
    claudeLogin,
    refreshTools,
    clearActivity,
  };
}
