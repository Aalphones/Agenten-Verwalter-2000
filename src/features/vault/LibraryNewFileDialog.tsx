import { useState } from 'react';
import type { ChangeEvent, ReactElement, SubmitEvent } from 'react';
import { Dialog } from '@/components/Dialog';
import { NAME_TAKEN_TEXT, validateNewName } from '@/features/vault/libraryPaths';
import type { NewNameCheck } from '@/features/vault/libraryPaths';
import { revealKeysOf } from '@/features/vault/libraryRows';
import type { LibraryEntry } from '@/features/vault/libraryRows';
import type { VaultTreeArtifact } from '@/lib/bindings/VaultTreeArtifact';
import type { VaultWriteOutcome } from '@/lib/bindings/VaultWriteOutcome';
import { commandErrorText } from '@/lib/errors';
import { writeVaultText } from '@/lib/vault';
import { useEnvironmentStore } from '@/stores/environment';
import { useLibraryStore } from '@/stores/library';
import './LibraryNewFileDialog.css';

const TITLE_ID = 'library-new-title';
const NAME_ID = 'library-new-name';
const MESSAGE_ID = 'library-new-message';

interface LibraryNewFileDialogProps {
  /** Der Ordner-Eintrag, in dem die Datei entsteht. */
  artifact: VaultTreeArtifact;
  /** Der Ordner, relativ zur Bibliothek. */
  folder: string;
  existingPaths: readonly string[];
  onClose: () => void;
}

/** Legt eine leere Datei in einem Ordner der Bibliothek an und öffnet sie im Editor. */
export function LibraryNewFileDialog({
  artifact,
  folder,
  existingPaths,
  onClose,
}: LibraryNewFileDialogProps): ReactElement {
  const [name, setName] = useState<string>('');
  const [isCreating, setIsCreating] = useState<boolean>(false);
  /** Warum der Kern nicht angelegt hat; endet mit dem nächsten Tippen. */
  const [refusal, setRefusal] = useState<string | null>(null);
  const check: NewNameCheck = validateNewName(folder, name.trim(), existingPaths);
  const isError: boolean = refusal !== null || check.state === 'invalid';
  const canCreate: boolean = check.state === 'valid' && refusal === null && !isCreating;

  async function create(path: string): Promise<void> {
    const outcome: VaultWriteOutcome = await writeVaultText({
      path,
      text: '',
      expectedHash: null,
      force: false,
      lineEnding: 'lf',
      bom: false,
    });
    if (outcome.kind !== 'saved') {
      // Ohne `expectedHash` gibt es kein `changed`; übrig ist `exists`.
      setRefusal(NAME_TAKEN_TEXT);
      setIsCreating(false);
      return;
    }
    const entry: LibraryEntry = {
      artifact,
      file: {
        path,
        size: outcome.size,
        modifiedMs: outcome.modifiedMs,
        editable: true,
        sections: [],
      },
    };
    onClose();
    const store = useLibraryStore.getState();
    store.expand(revealKeysOf(entry));
    store.showArrivedFile(entry, 'created', outcome.mirror);
    if (outcome.environment !== null) {
      useEnvironmentStore.getState().setStatus(outcome.environment);
    }
  }

  function handleSubmit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (!canCreate) {
      return;
    }
    setIsCreating(true);
    create(`${folder}/${name.trim()}`).catch((reason: unknown) => {
      console.error('Datei der Bibliothek nicht angelegt', reason);
      setRefusal(commandErrorText(reason));
      setIsCreating(false);
    });
  }

  // Während des Anlegens bleibt der Dialog offen, sonst ginge ein Fehler verloren.
  function close(): void {
    if (!isCreating) {
      onClose();
    }
  }

  return (
    <Dialog labelledBy={TITLE_ID} className="library-new" onClose={close}>
      <h3 id={TITLE_ID} className="library-new__title">
        Neue Datei
      </h3>
      <form onSubmit={handleSubmit}>
        <div className="library-new__fields">
          <span className="library-new__label">Ort</span>
          <span className="library-new__where">{folder}/</span>
          <label className="library-new__label" htmlFor={NAME_ID}>
            Name
          </label>
          <input
            id={NAME_ID}
            className="library-new__input"
            type="text"
            autoComplete="off"
            spellCheck={false}
            placeholder="z. B. notizen.md"
            aria-describedby={MESSAGE_ID}
            aria-invalid={isError}
            value={name}
            onChange={(event: ChangeEvent<HTMLInputElement>): void => {
              setName(event.target.value);
              setRefusal(null);
            }}
          />
          <span
            id={MESSAGE_ID}
            className={`library-new__message${isError ? ' library-new__message--error' : ''}`}
            aria-live="polite"
          >
            {refusal ?? check.message}
          </span>
        </div>
        <div className="library-new__actions">
          <button type="button" className="library__button library__button--quiet" onClick={close}>
            Abbrechen
          </button>
          <button
            type="submit"
            className="library__button library__button--primary"
            disabled={!canCreate}
          >
            Anlegen
          </button>
        </div>
      </form>
    </Dialog>
  );
}
