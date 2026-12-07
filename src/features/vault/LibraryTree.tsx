import { useEffect, useRef, useState } from 'react';
import type { KeyboardEvent, ReactElement } from 'react';
import { useVirtualizer, type VirtualItem } from '@tanstack/react-virtual';
import { treeIndent } from '@/features/files/treeIndent';
import { TreeToggle } from '@/features/files/TreeToggle';
import { LibraryKindMark } from '@/features/vault/LibraryKindMark';
import { expandStateOf, fileOpenKey } from '@/features/vault/libraryRows';
import type { LibraryRow } from '@/features/vault/libraryRows';
import { fileNameOf } from '@/features/vault/libraryPaths';
import { GroupIcon, PlusIcon, TrashIcon } from '@/features/vault/VaultIcons';
import './LibraryTree.css';

const OVERSCAN = 16;
const ROW_HEIGHT = 24;
const SUBGROUP_HEIGHT = 26;
const GROUP_HEIGHT = 30;
const ACTION_ICON_SIZE = 12;

type RowOf<Kind extends LibraryRow['kind']> = Extract<LibraryRow, { kind: Kind }>;
type FileRow = RowOf<'file'>;

interface LibraryTreeProps {
  rows: readonly LibraryRow[];
  openPath: string | null;
  /** `isOpen` ist der neue Zustand der Zeile. */
  onToggle: (key: string, isOpen: boolean) => void;
  onOpenFile: (path: string, line: number | null) => void;
  /** Eine `## `-Überschrift einer Datei mit lebenden Beispielen. */
  onOpenSection: (path: string, line: number) => void;
  /** „+“ an einem Ordner. */
  onNewFile: (folder: string) => void;
  onDeleteFile: (path: string) => void;
}

interface ItemProps {
  role: 'treeitem';
  tabIndex: number;
  'aria-level': number;
  'data-row-index': number;
  onClick: () => void;
  onKeyDown: (event: KeyboardEvent<HTMLDivElement>) => void;
  onFocus: () => void;
}

function estimateHeight(row: LibraryRow | undefined): number {
  if (row?.kind === 'group') {
    return GROUP_HEIGHT;
  }
  return row?.kind === 'subgroup' ? SUBGROUP_HEIGHT : ROW_HEIGHT;
}

function levelOf(row: LibraryRow): number {
  if (row.kind === 'group') {
    return 1;
  }
  return row.depth + 2;
}

/** Der Baum der Bibliothek: Gruppen mit angeheftetem Kopf, darunter Untergruppen, Einträge, Ordner
 *  und Dateien; virtualisiert, mit Pfeiltasten bedienbar wie der Baum der Dateien-Ansicht. */
export function LibraryTree({
  rows,
  openPath,
  onToggle,
  onOpenFile,
  onOpenSection,
  onNewFile,
  onDeleteFile,
}: LibraryTreeProps): ReactElement {
  const [activeKey, setActiveKey] = useState<string | null>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const focusPendingRef = useRef<boolean>(false);
  const revealedPathRef = useRef<string | null>(null);

  // Die Warnung gilt dem React Compiler, den das Projekt nicht nutzt; die Bibliothek schreibt ADR 002 vor.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: (): HTMLDivElement | null => scrollRef.current,
    estimateSize: (index: number): number => estimateHeight(rows[index]),
    getItemKey: (index: number): string => rows[index]?.key ?? String(index),
    overscan: OVERSCAN,
    // Schmal ist der Baum neben einer offenen Datei ausgeblendet: dort misst jede Zeile 0. Behielte der
    // Virtualisierer das, hätte der Baum beim Zurückkehren keine Höhe und zeichnete keine Zeile mehr.
    measureElement: (element: Element): number =>
      element.getBoundingClientRect().height ||
      estimateHeight(rows[Number(element.getAttribute('data-index'))]),
    // Eine angesprungene Zeile landet nicht unter der angehefteten Kopfzeile.
    scrollPaddingStart: GROUP_HEIGHT,
  });

  const foundIndex: number =
    activeKey === null ? -1 : rows.findIndex((row: LibraryRow) => row.key === activeKey);
  const activeIndex: number = foundIndex >= 0 ? foundIndex : 0;

  // Die geöffnete Datei rückt einmal in die Mitte, sobald ihre Zeile im Baum steht. Ohne Abhängigkeiten:
  // in schmaler Breite ist der Baum ausgeblendet und kann erst beim Anzeigen scrollen.
  const openIndex: number = rows.findIndex(
    (row: LibraryRow) => row.kind === 'file' && row.path === openPath,
  );
  useEffect(() => {
    if (openPath === null) {
      revealedPathRef.current = null;
      return;
    }
    const isShown: boolean = (scrollRef.current?.clientHeight ?? 0) > 0;
    if (isShown && openIndex >= 0 && revealedPathRef.current !== openPath) {
      revealedPathRef.current = openPath;
      virtualizer.scrollToIndex(openIndex, { align: 'center' });
    }
  });

  useEffect(() => {
    if (!focusPendingRef.current) {
      return;
    }
    const element: Element | null | undefined = scrollRef.current?.querySelector(
      `[data-row-index="${String(activeIndex)}"]`,
    );
    if (element instanceof HTMLElement) {
      focusPendingRef.current = false;
      element.focus({ preventScroll: true });
    }
  });

  function activate(row: LibraryRow): void {
    if (row.kind === 'file') {
      onOpenFile(row.path, row.textHitLine);
      return;
    }
    if (row.kind === 'section') {
      onOpenSection(row.path, row.line);
      return;
    }
    onToggle(row.key, !row.isOpen);
  }

  /** Klappt eine Zeile mit etwas darunter auf oder zu; bei einer Datei den Schlüssel ihrer Abschnitte. */
  function toggleRow(row: LibraryRow): void {
    const state: boolean | null = expandStateOf(row);
    if (state === null) {
      return;
    }
    onToggle(row.kind === 'file' ? fileOpenKey(row.path) : row.key, !state);
  }

  function moveTo(index: number): void {
    const row: LibraryRow | undefined = rows[index];
    if (row === undefined) {
      return;
    }
    setActiveKey(row.key);
    focusPendingRef.current = true;
    virtualizer.scrollToIndex(index, { align: 'auto' });
  }

  function handleKeyDown(
    event: KeyboardEvent<HTMLDivElement>,
    index: number,
    row: LibraryRow,
  ): void {
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        moveTo(index + 1);
        return;
      case 'ArrowUp':
        event.preventDefault();
        moveTo(index - 1);
        return;
      case 'ArrowRight':
        if (expandStateOf(row) === false) {
          event.preventDefault();
          toggleRow(row);
        }
        return;
      case 'ArrowLeft':
        if (expandStateOf(row) === true) {
          event.preventDefault();
          toggleRow(row);
        }
        return;
      case 'Enter':
      case ' ':
        event.preventDefault();
        activate(row);
        return;
      default:
        return;
    }
  }

  function itemProps(row: LibraryRow, index: number): ItemProps {
    return {
      role: 'treeitem',
      tabIndex: index === activeIndex ? 0 : -1,
      'aria-level': levelOf(row),
      'data-row-index': index,
      onClick: (): void => {
        setActiveKey(row.key);
        activate(row);
      },
      onKeyDown: (event: KeyboardEvent<HTMLDivElement>): void => {
        handleKeyDown(event, index, row);
      },
      onFocus: (): void => {
        setActiveKey(row.key);
      },
    };
  }

  function renderGroupContent(row: RowOf<'group'>): ReactElement {
    return (
      <>
        <TreeToggle open={row.isOpen} />
        <span className="library__group-icon">
          <GroupIcon group={row.group} />
        </span>
        <span className="library__group-label">{row.label}</span>
        <span className="library__count">{row.count}</span>
      </>
    );
  }

  function renderUnsaved(): ReactElement {
    return <span className="library__unsaved">ungespeichert</span>;
  }

  function renderFile(row: FileRow, index: number): ReactElement {
    return (
      <div
        className={`library__row${row.isArtifact ? ' library__row--artifact-file' : ''}${
          row.isSelected ? ' library__row--selected' : ''
        }`}
        style={treeIndent(row.depth)}
        title={row.path}
        aria-selected={row.isSelected}
        {...itemProps(row, index)}
      >
        {row.sectionCount > 0 ? (
          // Nur der Pfeil klappt auf und zu; ein Klick auf den Namen öffnet die Datei.
          <span
            role="presentation"
            onClick={(event): void => {
              event.stopPropagation();
              toggleRow(row);
            }}
          >
            <TreeToggle open={row.isOpen} />
          </span>
        ) : (
          <TreeToggle open={null} />
        )}
        <LibraryKindMark path={row.path} />
        <span className={`library__name${row.isNew ? ' library__name--new' : ''}`}>
          {row.label}
        </span>
        {row.textHitLine !== null && <span className="library__text-hit">im Text</span>}
        {row.isUnsaved && renderUnsaved()}
      </div>
    );
  }

  function renderRow(row: LibraryRow | undefined, index: number): ReactElement | null {
    if (row === undefined) {
      return null;
    }
    if (row.kind === 'file') {
      return renderFile(row, index);
    }
    if (row.kind === 'section') {
      return (
        <div
          className="library__row library__row--section"
          style={treeIndent(row.depth)}
          title={`${row.label} (Zeile ${String(row.line)})`}
          {...itemProps(row, index)}
        >
          <TreeToggle open={null} />
          <span className="library__name">{row.label}</span>
        </div>
      );
    }
    if (row.kind === 'group') {
      return (
        <div
          className="library__group"
          data-group={row.group}
          aria-expanded={row.isOpen}
          {...itemProps(row, index)}
        >
          {renderGroupContent(row)}
        </div>
      );
    }
    return (
      <div
        className={`library__row library__row--${row.kind}`}
        style={treeIndent(row.depth)}
        title={rowTitle(row)}
        aria-expanded={row.isOpen}
        {...itemProps(row, index)}
      >
        <TreeToggle open={row.isOpen} />
        <span className="library__name">{row.label}</span>
        {row.kind === 'artifact' && row.isUnsaved && renderUnsaved()}
        <span className="library__count">{row.count}</span>
      </div>
    );
  }

  /** Der Knopf rechts in der Zeile: Mülleimer an Dateien, „+“ an Ordnern. Er liegt neben der
   *  Zeile, damit Klick und Tasten nicht auch sie treffen. */
  function renderAction(row: LibraryRow | undefined, index: number): ReactElement | null {
    if (
      row === undefined ||
      row.kind === 'group' ||
      row.kind === 'subgroup' ||
      row.kind === 'section' ||
      (row.kind === 'folder' && !row.canCreate)
    ) {
      return null;
    }
    const isDelete: boolean = row.kind === 'file';
    const label: string = isDelete
      ? `${fileNameOf(row.path)} löschen`
      : `Neue Datei in ${row.label}`;
    return (
      <button
        type="button"
        className={`library__row-action${isDelete ? ' library__row-action--delete' : ''}`}
        title={label}
        aria-label={label}
        // Mit Tab erreichbar von der Zeile aus, die gerade den Fokus der Pfeiltasten hat.
        tabIndex={index === activeIndex ? 0 : -1}
        onFocus={(): void => {
          setActiveKey(row.key);
        }}
        onClick={(): void => {
          if (isDelete) {
            onDeleteFile(row.path);
          } else {
            onNewFile(row.path);
          }
        }}
      >
        {isDelete ? <TrashIcon size={ACTION_ICON_SIZE} /> : <PlusIcon size={ACTION_ICON_SIZE} />}
      </button>
    );
  }

  function itemClassName(row: LibraryRow | undefined): string {
    if (row === undefined || row.kind === 'group') {
      return 'library__item';
    }
    const classes: string[] = [
      'library__item',
      'library__item--body',
      `library__item--${row.group}`,
    ];
    if (row.kind !== 'subgroup') {
      classes.push('library__item--actionable');
    }
    if (row.kind === 'file' && row.isSelected) {
      classes.push('library__item--selected');
    }
    return classes.join(' ');
  }

  function rowTitle(row: RowOf<'subgroup' | 'artifact' | 'folder'>): string {
    if (row.kind === 'artifact') {
      return row.title;
    }
    return row.kind === 'folder' ? row.path : row.label;
  }

  // Der Kopf der Gruppe, in der die Ansicht gerade steht, bleibt oben stehen. Es ist immer nur einer,
  // so können sich Köpfe nicht überlagern.
  function renderPinnedHead(): ReactElement | null {
    const offset: number = virtualizer.scrollOffset ?? 0;
    let pinned: RowOf<'group'> | null = null;
    for (const item of virtualizer.measurementsCache) {
      if (item.start > offset) {
        break;
      }
      const row: LibraryRow | undefined = rows[item.index];
      if (row?.kind === 'group') {
        pinned = item.start < offset ? row : null;
      }
    }
    if (pinned === null) {
      return null;
    }
    const head: RowOf<'group'> = pinned;
    return (
      <div className="library__pin">
        <div
          className="library__group library__group--pinned"
          data-group={head.group}
          role="presentation"
          onClick={(): void => {
            activate(head);
          }}
        >
          {renderGroupContent(head)}
        </div>
      </div>
    );
  }

  return (
    <div ref={scrollRef} className="library__tree" role="tree" aria-label="Dateien der Bibliothek">
      {renderPinnedHead()}
      <div
        className="library__tree-surface"
        style={{ height: `${String(virtualizer.getTotalSize())}px` }}
      >
        {virtualizer.getVirtualItems().map((item: VirtualItem) => {
          const row: LibraryRow | undefined = rows[item.index];
          return (
            <div
              key={item.key}
              ref={virtualizer.measureElement}
              data-index={item.index}
              className={itemClassName(row)}
              style={{ transform: `translateY(${String(item.start)}px)` }}
            >
              {renderRow(row, item.index)}
              {renderAction(row, item.index)}
            </div>
          );
        })}
      </div>
    </div>
  );
}
