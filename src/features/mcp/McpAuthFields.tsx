import type { ChangeEvent, ReactElement } from 'react';
import { callbackAddress } from '@/features/mcp/mcpFormState';
import type { McpFormState } from '@/features/mcp/mcpFormState';
import type { McpEntryAuth } from '@/lib/bindings/McpEntryAuth';
import './McpAuthBlock.css';

const AUTH_OPTIONS: readonly { value: McpEntryAuth; label: string }[] = [
  { value: 'none', label: 'Keine nötig' },
  { value: 'token', label: 'Token' },
  { value: 'oauth', label: 'OAuth-Login' },
];

interface McpAuthFieldsProps {
  form: McpFormState;
  hasSavedToken: boolean;
  isSaving: boolean;
  error: string | null;
  onChange: (change: Partial<McpFormState>) => void;
  onLogin: () => void;
}

export function McpAuthFields({
  form,
  hasSavedToken,
  isSaving,
  error,
  onChange,
  onLogin,
}: McpAuthFieldsProps): ReactElement {
  const serverName: string = form.name.trim() || 'Neuer Server';

  function renderToken(): ReactElement {
    return (
      <div className="mcp-auth__box">
        <label className="mcp-form__field">
          <span className="mcp-form__label">Token</span>
          <input
            type="password"
            className="mcp-form__input mcp-form__input--mono"
            autoComplete="new-password"
            placeholder={hasSavedToken ? 'unverändert' : 'Token oder ${VARIABLE}'}
            value={form.token}
            onChange={(event: ChangeEvent<HTMLInputElement>) => {
              onChange({ token: event.target.value });
            }}
          />
        </label>
        <span className="mcp-form__message">
          Wird als Header „Authorization: Bearer …“ gespeichert. Weitere Header stehen darunter.
        </span>
      </div>
    );
  }

  function renderOauth(): ReactElement {
    return (
      <div className="mcp-auth__box">
        <div className="mcp-auth__actions">
          <button
            type="button"
            className="mcp-dialog__button mcp-dialog__button--primary"
            aria-label={`${serverName}: Im Browser anmelden`}
            disabled={isSaving}
            onClick={onLogin}
          >
            Im Browser anmelden
          </button>
          <span className="mcp-form__message">Das Token landet im Windows-Anmeldespeicher.</span>
        </div>
        <details open={error !== null || undefined}>
          <summary>Erweitert – nur wenn der Server das verlangt</summary>
          <div className="mcp-auth__advanced">
            <label className="mcp-form__field">
              <span className="mcp-form__label">Client-ID</span>
              <input
                type="text"
                className="mcp-form__input mcp-form__input--mono"
                placeholder="sonst automatisch"
                value={form.clientId}
                onChange={(event: ChangeEvent<HTMLInputElement>) => {
                  onChange({ clientId: event.target.value });
                }}
              />
            </label>
            <label className="mcp-form__field">
              <span className="mcp-form__label">Berechtigungen (Scopes)</span>
              <input
                type="text"
                className="mcp-form__input mcp-form__input--mono"
                placeholder="sonst laut Server"
                value={form.scopes}
                onChange={(event: ChangeEvent<HTMLInputElement>) => {
                  onChange({ scopes: event.target.value });
                }}
              />
            </label>
            <label className="mcp-form__field">
              <span className="mcp-form__label">Rückruf-Port</span>
              <input
                type="number"
                min={1}
                max={65535}
                className="mcp-form__input mcp-form__input--mono"
                placeholder="33418"
                value={form.callbackPort}
                onChange={(event: ChangeEvent<HTMLInputElement>) => {
                  onChange({ callbackPort: event.target.value });
                }}
              />
            </label>
            {error === null && (
              <span className="mcp-form__message mcp-form__mono">
                Rückruf-Adresse {callbackAddress(form)}
              </span>
            )}
          </div>
        </details>
        <span className="mcp-form__message">
          Claude führt eine eigene Anmeldung. Nach dem Speichern gibt es dafür „Für Claude
          anmelden“.
        </span>
      </div>
    );
  }

  return (
    <fieldset className="mcp-form__fieldset" disabled={isSaving}>
      <legend className="mcp-form__label">Anmeldung</legend>
      <div className="mcp-auth__options">
        {AUTH_OPTIONS.map(({ value, label }) => (
          <label key={value} className="mcp-auth__option">
            <input
              type="radio"
              name="mcp-auth-kind"
              value={value}
              checked={form.authKind === value}
              onChange={() => {
                onChange({ authKind: value });
              }}
            />
            {label}
          </label>
        ))}
      </div>
      {form.authKind === 'none' && (
        <span className="mcp-form__message">
          Verlangt der Server später eine Anmeldung, steht in der Liste „Anmelden“.
        </span>
      )}
      {form.authKind === 'token' && renderToken()}
      {form.authKind === 'oauth' && renderOauth()}
      {error !== null && (
        <span className="mcp-form__message mcp-form__message--error" role="alert">
          {error}
        </span>
      )}
    </fieldset>
  );
}
