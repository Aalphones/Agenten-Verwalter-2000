import type { ReactElement } from 'react';
import { fileKindLabel } from '@/features/vault/libraryPaths';
import type { FileKind } from '@/features/vault/libraryPaths';
import './LibraryKindMark.css';

/** Das Typkürzel vor einer Datei. */
export function LibraryKindMark({ path }: { path: string }): ReactElement {
  const kind: FileKind = fileKindLabel(path);
  return (
    <span className={`library__kind library__kind--${kind.tone}`} aria-hidden="true">
      {kind.label}
    </span>
  );
}
