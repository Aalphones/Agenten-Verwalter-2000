import { useEffect, useRef } from 'react';
import type { ChangeEvent, ReactElement } from 'react';
import { formatClock } from '@/features/context/formatTokens';
import { SearchIcon } from '@/features/vault/VaultIcons';
import type { VaultStatus } from '@/lib/bindings/VaultStatus';
import { useEnvironmentStore } from '@/stores/environment';
import { useLibraryStore } from '@/stores/library';
import './LibraryToolbar.css';

interface LibraryToolbarProps {
  /** `null`, bis der erste Stand da ist. */
  status: VaultStatus | null;
  /** Der Baum ist noch nicht da. */
  isLoading: boolean;
  isScanning: boolean;
  unsavedCount: number;
  searchError: string | null;
}

function summaryText(status: VaultStatus | null): string {
  if (status === null) {
    return '';
  }
  const files = `${String(status.files)} Dateien`;
  return status.scannedAt === null
    ? files
    : `${files} · Stand ${formatClock(Number(status.scannedAt))}`;
}

/** Die Leiste über dem Baum: Stand der Bibliothek links, Suchfeld rechts. */
export function LibraryToolbar({
  status,
  isLoading,
  isScanning,
  unsavedCount,
  searchError,
}: LibraryToolbarProps): ReactElement {
  const inputRef = useRef<HTMLInputElement>(null);
  const mirrorError: string | null = useEnvironmentStore((state) => state.mirrorError);
  const saveMirrorError: string | null = useLibraryStore((state) =>
    state.lastSaved?.mirror.state === 'failed' && !state.lastSaved.isMirrorRetried
      ? state.lastSaved.mirror.message
      : null,
  );
  const filter: string = useLibraryStore((state) => state.filter);
  const setFilter = useLibraryStore((state) => state.setFilter);
  const showTree = useLibraryStore((state) => state.showTree);
  const isFilterFocusPending: boolean = useLibraryStore((state) => state.isFilterFocusPending);
  const clearFilterFocus = useLibraryStore((state) => state.clearFilterFocus);

  useEffect(() => {
    if (isFilterFocusPending) {
      inputRef.current?.focus();
      inputRef.current?.select();
      clearFilterFocus();
    }
  }, [isFilterFocusPending, clearFilterFocus]);

  function renderState(): ReactElement {
    // Scheitert das Spiegeln beim Speichern, stünde hier sonst „gespiegelt“ über der Fehlerleiste.
    const failure: string | null = mirrorError ?? saveMirrorError;
    if (failure !== null) {
      return (
        <span className="library__state library__state--error" title={failure}>
          Abgleich gescheitert
        </span>
      );
    }
    if (unsavedCount > 0) {
      return (
        <span className="library__state library__state--waiting">{unsavedCount} ungespeichert</span>
      );
    }
    return <span className="library__state">gespiegelt</span>;
  }

  return (
    <div className="library__toolbar">
      <span className="library__summary">
        {isLoading ? 'Index wird aufgebaut …' : summaryText(status)}
      </span>
      {!isLoading && renderState()}
      <span className="library__spacer" />
      <div className="library__search">
        <div className="library__search-field">
          <span className="library__search-icon">
            <SearchIcon size={13} />
          </span>
          <input
            ref={inputRef}
            type="search"
            className="library__search-input"
            placeholder="Name oder Inhalt suchen"
            aria-label="Dateien nach Name oder Inhalt suchen"
            value={filter}
            onChange={(event: ChangeEvent<HTMLInputElement>): void => {
              setFilter(event.target.value);
              // Die Treffer stehen im Baum; schmal ist er sonst verdeckt.
              showTree();
            }}
          />
          <kbd className="library__kbd">Ctrl K</kbd>
        </div>
        {isScanning && !isLoading && (
          <p className="library__search-note" role="status">
            Index wird aufgebaut …
          </p>
        )}
        {searchError !== null && (
          <p className="library__search-note library__search-note--error" role="alert">
            {searchError}
          </p>
        )}
      </div>
    </div>
  );
}
