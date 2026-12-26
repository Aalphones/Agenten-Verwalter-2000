import { useId, useRef, useState } from 'react';
import type { ChangeEvent, ReactElement, SubmitEvent } from 'react';
import { Dialog } from '@/components/Dialog';
import type { ModelProvider } from '@/lib/bindings/ModelProvider';
import { deleteProvider, providerErrorText, saveProvider } from '@/lib/providers';
import './ModelProviderDialog.css';

const VENICE_URL = 'https://api.venice.ai/api/v1';

export type ProviderAction =
  { kind: 'add' } | { kind: 'edit' | 'replace' | 'delete'; provider: ModelProvider };

const ACTION_TITLE: Record<ProviderAction['kind'], string> = {
  add: 'Anbieter hinzufügen',
  edit: 'Anbieter bearbeiten',
  replace: 'Schlüssel ersetzen',
  delete: 'Anbieter löschen',
};

interface ModelProviderDialogProps {
  action: ProviderAction;
  onClose: () => void;
  onChanged: (conflict: boolean) => void;
}

export function ModelProviderDialog({
  action,
  onClose,
  onChanged,
}: ModelProviderDialogProps): ReactElement {
  const provider = action.kind === 'add' ? null : action.provider;
  const [name, setName] = useState(provider?.name ?? '');
  const [baseUrl, setBaseUrl] = useState(provider?.baseUrl ?? '');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const inFlight = useRef(false);
  const keyInput = useRef<HTMLInputElement>(null);
  const titleId = useId();
  const helpId = useId();

  function close(): void {
    if (!inFlight.current) onClose();
  }

  function applyVenice(): void {
    setName((current) => (current.trim() === '' ? 'Venice' : current));
    setBaseUrl(VENICE_URL);
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (inFlight.current) return;
    inFlight.current = true;
    setBusy(true);
    setError(null);
    try {
      if (action.kind === 'delete') {
        await deleteProvider(action.provider);
      } else {
        const newKey = keyInput.current?.value ?? '';
        if (keyInput.current !== null) keyInput.current.value = '';
        await saveProvider({
          id: provider?.id ?? null,
          expectedRevision: provider?.revision ?? null,
          name,
          baseUrl,
          newKey: newKey === '' ? null : newKey,
        });
      }
      onChanged(false);
    } catch (reason: unknown) {
      if (reason === 'conflict') {
        onChanged(true);
      } else {
        setError(providerErrorText(reason));
      }
    } finally {
      inFlight.current = false;
      setBusy(false);
    }
  }

  function renderFields(): ReactElement {
    if (action.kind === 'delete') {
      return (
        <p>
          „{action.provider.name}“ wird für neue Aufrufe gesperrt. Der gespeicherte API-Schlüssel
          wird entfernt.
        </p>
      );
    }
    const showAddress = action.kind !== 'replace';
    const needsKey = action.kind !== 'edit';
    return (
      <>
        {action.kind === 'add' && (
          <button type="button" onClick={applyVenice}>
            Vorlage Venice
          </button>
        )}
        {showAddress && (
          <>
            <label>
              Name
              <input
                value={name}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => {
                  setName(event.target.value);
                }}
                required
              />
            </label>
            <label>
              HTTPS-Basisadresse
              <input
                type="url"
                value={baseUrl}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => {
                  setBaseUrl(event.target.value);
                }}
                required
              />
            </label>
          </>
        )}
        {action.kind === 'replace' && <p>{action.provider.name}</p>}
        <label>
          {needsKey ? 'API-Schlüssel' : 'Neuer API-Schlüssel (optional)'}
          <input
            ref={keyInput}
            type="password"
            autoComplete="new-password"
            spellCheck={false}
            aria-describedby={helpId}
            required={needsKey}
          />
        </label>
        <p id={helpId} className="model-provider-dialog__hint">
          {action.kind === 'edit'
            ? 'Bei gleicher Adresse bleibt der vorhandene Schlüssel gültig, wenn das Feld leer ist. Eine neue Adresse braucht einen neuen Schlüssel. Gespeicherte Sessions können den bisherigen Anbieter dann nicht mehr für neue Aufrufe nutzen.'
            : 'Der Schlüssel wird in der Windows-Anmeldeinformationsverwaltung gespeichert.'}
        </p>
      </>
    );
  }

  return (
    <Dialog labelledBy={titleId} className="model-provider-dialog" onClose={close}>
      <h2 id={titleId}>{ACTION_TITLE[action.kind]}</h2>
      <form
        onSubmit={(event): void => {
          void submit(event);
        }}
      >
        <fieldset disabled={busy}>{renderFields()}</fieldset>
        {error !== null && (
          <p role="alert" className="model-provider-dialog__error">
            {error}
          </p>
        )}
        <div className="model-provider-dialog__actions">
          <button type="button" disabled={busy} onClick={close}>
            Abbrechen
          </button>
          <button type="submit" disabled={busy}>
            {action.kind === 'delete' ? 'Löschen' : 'Speichern'}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
