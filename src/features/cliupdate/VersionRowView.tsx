import type { ReactElement } from 'react';
import { SettingRow } from '@/features/settings/SettingRow';
import type { SettingId } from '@/features/settings/settingsCatalog';
import type { VersionView } from '@/features/cliupdate/useVersionStatus';
import type { CodexVersionStatus } from '@/lib/bindings/CodexVersionStatus';
import './CliVersionRow.css';

interface VersionRowViewProps {
  settingId: SettingId;
  version: VersionView<CodexVersionStatus>;
  /** Hinweis unter der Zeile, solange die Aktualisierung läuft. */
  updatingHint: string;
}

/** Die Version eines Agenten mit „Nach Updates suchen“ und „Aktualisieren“; Aufbau und Stil wie bei Claude. */
export function VersionRowView({
  settingId,
  version,
  updatingHint,
}: VersionRowViewProps): ReactElement {
  const { status, isLoading, check, update } = version;
  const isUpdating: boolean = status?.isUpdating === true;

  function renderVersions(loaded: CodexVersionStatus): ReactElement {
    return (
      <span className="cli-version-row__versions">
        <span className="cli-version-row__current">
          {loaded.installed !== null ? `Version ${loaded.installed}` : 'Version unbekannt'}
        </span>
        {renderAvailability(loaded)}
      </span>
    );
  }

  function renderAvailability(loaded: CodexVersionStatus): ReactElement | null {
    if (loaded.installed === null || loaded.latest === null) {
      return null;
    }
    if (loaded.hasUpdate) {
      return <span className="cli-version-row__available">Version {loaded.latest} verfügbar</span>;
    }
    return <span className="cli-version-row__extra">aktuell</span>;
  }

  function renderMessages(loaded: CodexVersionStatus): ReactElement[] {
    const messages: ReactElement[] = [];
    if (loaded.note !== null) {
      messages.push(
        <span key="note" className="cli-version-row__hint">
          {loaded.note}
        </span>,
      );
    }
    if (loaded.latestError !== null) {
      messages.push(
        <span key="latest" className="cli-version-row__error">
          Neue Version nicht abfragbar: {loaded.latestError}
        </span>,
      );
    }
    return messages;
  }

  function renderOutcome(loaded: CodexVersionStatus): ReactElement | null {
    const outcome = loaded.lastUpdate;
    if (outcome === null || isUpdating) {
      return null;
    }
    return (
      <div className="cli-version-row__outcome" role="status">
        <p className={outcome.succeeded ? 'cli-version-row__hint' : 'cli-version-row__error'}>
          {outcome.succeeded
            ? 'Aktualisierung abgeschlossen. Die neue Version gilt für Sessions, die danach starten; laufende behalten die alte.'
            : 'Aktualisierung fehlgeschlagen.'}
        </p>
        {outcome.output !== '' && <pre className="cli-version-row__output">{outcome.output}</pre>}
      </div>
    );
  }

  function renderState(): ReactElement {
    if (status === null) {
      return <span className="cli-version-row__plain">{isLoading ? 'Lädt …' : '—'}</span>;
    }
    return (
      <>
        {renderVersions(status)}
        {renderMessages(status)}
      </>
    );
  }

  function renderActions(): ReactElement {
    const canUpdate: boolean = status?.canUpdate === true && status.hasUpdate;
    return (
      <div className="cli-version-row__actions">
        <button
          type="button"
          className="settings-view__button"
          disabled={isLoading || isUpdating}
          onClick={check}
        >
          Nach Updates suchen
        </button>
        {canUpdate && (
          <button
            type="button"
            className="settings-view__button"
            disabled={isUpdating}
            onClick={update}
          >
            {isUpdating ? 'Aktualisiert …' : 'Aktualisieren'}
          </button>
        )}
      </div>
    );
  }

  return (
    <SettingRow id={settingId}>
      <div className="cli-version-row">
        <div className="cli-version-row__main">
          <span className="cli-version-row__state">{renderState()}</span>
          {renderActions()}
        </div>
        {isUpdating && (
          <p className="cli-version-row__hint" role="status">
            {updatingHint}
          </p>
        )}
        {status !== null && renderOutcome(status)}
      </div>
    </SettingRow>
  );
}
