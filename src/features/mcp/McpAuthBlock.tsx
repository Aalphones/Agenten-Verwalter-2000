import type { ReactElement } from 'react';
import type { McpConfigEntry } from '@/lib/bindings/McpConfigEntry';
import type { McpRowActivity } from '@/features/mcp/useMcpActions';
import './McpAuthBlock.css';

export interface McpRowActions {
  activity: McpRowActivity | undefined;
  canStartLogin: boolean;
  login: () => void;
  cancelLogin: () => void;
  logout: () => void;
  claudeLogin: () => void;
  refreshTools: () => void;
}

interface McpAuthBlockProps {
  name: string;
  entry: McpConfigEntry | null;
  needsLogin: boolean;
  isBusy: boolean;
  actions: McpRowActions;
}

/** Die gemeinsame Anmeldung und die eigene Anmeldung von Claude stehen bei der Server-Zeile. */
export function McpAuthBlock({
  name,
  entry,
  needsLogin,
  isBusy,
  actions,
}: McpAuthBlockProps): ReactElement {
  const { activity } = actions;
  const usesOauth: boolean =
    entry?.auth === 'oauth' ||
    (entry?.transport === 'http' &&
      entry.auth !== 'token' &&
      (needsLogin || activity?.hasUsedOauth === true || activity?.pending === 'login'));
  const isLoggedIn: boolean = entry?.login === 'loggedIn';
  const isWaiting: boolean = activity?.pending === 'login';

  function renderLogin(): ReactElement {
    if (isWaiting) {
      return (
        <>
          <span role="status">{name}: Warte auf den Browser …</span>
          <button
            type="button"
            className="mcp-dialog__button mcp-dialog__button--small"
            aria-label={`Anmeldung für ${name} abbrechen`}
            onClick={actions.cancelLogin}
          >
            Abbrechen
          </button>
        </>
      );
    }
    if (isLoggedIn) {
      return (
        <>
          <span>OAuth · angemeldet für Autark, Codex und Gemini</span>
          <button
            type="button"
            className="mcp-dialog__link"
            aria-label={`${name} abmelden`}
            disabled={isBusy}
            onClick={actions.logout}
          >
            Abmelden
          </button>
        </>
      );
    }
    return (
      <>
        <span>OAuth · Nicht angemeldet</span>
        <button
          type="button"
          className="mcp-dialog__button mcp-dialog__button--small mcp-dialog__button--primary"
          aria-label={`${name}: Im Browser anmelden`}
          disabled={isBusy || !actions.canStartLogin}
          onClick={actions.login}
        >
          Im Browser anmelden
        </button>
      </>
    );
  }

  return (
    <>
      {entry !== null && (
        <>
          <dt className="mcp-details__term">Anmeldung</dt>
          <dd className="mcp-details__value mcp-auth__actions">
            {usesOauth ? renderLogin() : entry.auth === 'token' ? 'Token · gespeichert' : 'Keine'}
          </dd>
        </>
      )}
      {usesOauth && (
        <>
          <dt className="mcp-details__term">Claude</dt>
          <dd className="mcp-details__value mcp-auth__actions">
            <span>Claude führt eine eigene Anmeldung.</span>
            <button
              type="button"
              className="mcp-dialog__button mcp-dialog__button--small"
              aria-label={`${name}: Für Claude anmelden`}
              disabled={isBusy}
              onClick={actions.claudeLogin}
            >
              Für Claude anmelden
            </button>
          </dd>
        </>
      )}
    </>
  );
}
