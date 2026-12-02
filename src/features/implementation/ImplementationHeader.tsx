import { useState, type ReactElement } from 'react';
import { Popover } from '@/components/Popover';
import { StatusIcon } from '@/components/StatusIcon';
import { formatCount } from '@/features/changes/changesScope';
import { ReceiptIcon } from '@/features/consumption/ConsumptionIcons';
import { IMPLEMENTATION_MENU_TITLE, MENU_LABEL } from '@/features/consumption/consumptionTexts';
import { activeLaneCount } from '@/features/implementation/implementationOrder';
import {
  implementationTitle,
  lanesActiveText,
  VIEW_LABEL,
} from '@/features/implementation/implementationTexts';
import { stateIcon, stateLabel } from '@/features/implementation/stationState';
import { PencilIcon } from '@/features/notes/PencilIcon';
import { FRESH_TITLE, TIDYING_TAB_TITLE } from '@/features/report/reportTexts';
import type { ImplementationView } from '@/lib/bindings/ImplementationView';
import type { NotePlacement } from '@/lib/bindings/NotePlacement';
import { IMPLEMENTATION_VIEWS, type ImplementationViewKind } from '@/stores/sessions';
import { useSettingsStore } from '@/stores/settings';
import '@/app/SessionHeader.css';
import './ImplementationBar.css';

interface ImplementationHeaderProps {
  implementation: ImplementationView;
  projectName: string;
  activeView: ImplementationViewKind;
  /** Ohne Repository gibt es keine Dateien und keinen Reiter dafür. */
  hasChanges: boolean;
  /** Dateien unter „Alle“; `null`, solange die Changes nicht gelesen sind. */
  changesCount: number | null;
  /** Artefakte aus Sessions der Umsetzung; „Artefakte“ erscheint erst ab dem ersten. */
  artifactCount: number;
  /** „Review“ erscheint, sobald eine Phase begonnen hat. */
  hasReport: boolean;
  /** Eine Phase ist fertig, seit der Bericht zuletzt offen war: Punkt am Reiter. */
  hasFreshReport: boolean;
  /** Haiku ordnet gerade eine Phase des Berichts: blauer Punkt am Reiter. */
  isReportTidying: boolean;
  onShowView: (view: ImplementationViewKind) => void;
  onOpenProject: () => void;
  /** Laufende Terminals des Vorhabens. */
  terminalCount: number;
  isTerminalOpen: boolean;
  onToggleTerminal: () => void;
}

/** Kopfzeile „<Vorhaben> › Umsetzung <Name>“ mit den Reitern „Ablauf · Dateien · Artefakte“ und dem
 *  Fortschritt. */
export function ImplementationHeader({
  implementation,
  projectName,
  activeView,
  hasChanges,
  changesCount,
  artifactCount,
  hasReport,
  hasFreshReport,
  isReportTidying,
  onShowView,
  onOpenProject,
  terminalCount,
  isTerminalOpen,
  onToggleTerminal,
}: ImplementationHeaderProps): ReactElement {
  const [isMoreOpen, setIsMoreOpen] = useState<boolean>(false);
  const notePlacement: NotePlacement = useSettingsStore(
    (state) => state.settings?.notePlacement ?? 'dock',
  );
  const views: readonly ImplementationViewKind[] = IMPLEMENTATION_VIEWS.filter(
    (view: ImplementationViewKind) =>
      view !== 'consumption' &&
      (view === 'flow' ||
        (view === 'files' && hasChanges) ||
        (view === 'review' && hasReport) ||
        (view === 'artifacts' && artifactCount > 0) ||
        (view === 'note' && notePlacement === 'tab')),
  );
  const activeLanes: number = activeLaneCount(implementation);
  return (
    <header className="session-header">
      <div className="session-header__title">
        <button
          type="button"
          className="session-header__project"
          title="Übersicht des Vorhabens öffnen"
          onClick={onOpenProject}
        >
          {projectName}
        </button>
        <svg
          className="session-header__crumb"
          width="11"
          height="11"
          viewBox="0 0 12 12"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M4.5 2.5 8 6l-3.5 3.5" />
        </svg>
        <h1 className="session-header__name">{implementationTitle(implementation)}</h1>
        <span
          className={`session-header__status session-header__status--${stateIcon(implementation.urgency)}`}
        >
          <StatusIcon status={stateIcon(implementation.urgency)} size={10} />
          <span>{stateLabel(implementation.urgency)}</span>
        </span>
        {activeLanes >= 2 && (
          <span className="implementation-bar__lanes">{lanesActiveText(activeLanes)}</span>
        )}
      </div>
      <div className="session-header__tabs" role="tablist" aria-label="Ansicht">
        {views.map((view: ImplementationViewKind) => (
          <button
            key={view}
            type="button"
            className={`session-header__tab${view === activeView ? ' session-header__tab--active' : ''}`}
            role="tab"
            aria-selected={view === activeView}
            onClick={(): void => {
              onShowView(view);
            }}
          >
            {view === 'note' && <PencilIcon />}
            {VIEW_LABEL[view]}
            {view === 'files' && changesCount !== null && changesCount > 0 && (
              <span className="session-header__tab-count">{formatCount(changesCount)}</span>
            )}
            {view === 'review' && isReportTidying && (
              <span
                className="session-header__tab-dot session-header__tab-dot--tidying"
                title={TIDYING_TAB_TITLE}
              />
            )}
            {view === 'review' && !isReportTidying && hasFreshReport && view !== activeView && (
              <span className="session-header__tab-dot" title={FRESH_TITLE} />
            )}
            {view === 'artifacts' && (
              <span className="session-header__tab-count">{formatCount(artifactCount)}</span>
            )}
          </button>
        ))}
      </div>
      <div className="session-header__tools">
        <button
          type="button"
          className={`session-header__background${isTerminalOpen ? ' session-header__background--active' : ''}`}
          aria-pressed={isTerminalOpen}
          aria-label="Terminal ein-/ausblenden"
          title="Terminal ein-/ausblenden (Strg+Ö)"
          onClick={onToggleTerminal}
        >
          <span className="session-header__mono">&gt;_</span>
          {terminalCount > 0 && (
            <span className="session-header__background-count">{String(terminalCount)}</span>
          )}
        </button>
        <div className="session-header__anchor">
          <button
            type="button"
            className="session-header__button session-header__button--icon"
            aria-expanded={isMoreOpen}
            aria-label="Weitere Aktionen"
            title="Weitere Aktionen"
            onClick={(): void => {
              setIsMoreOpen((current: boolean): boolean => !current);
            }}
          >
            <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
              <circle cx="2.2" cy="6" r="1.1" fill="currentColor" />
              <circle cx="6" cy="6" r="1.1" fill="currentColor" />
              <circle cx="9.8" cy="6" r="1.1" fill="currentColor" />
            </svg>
          </button>
          {isMoreOpen && (
            <Popover
              label="Weitere Aktionen"
              placement="below"
              align="end"
              width={200}
              onClose={(): void => {
                setIsMoreOpen(false);
              }}
            >
              <button
                type="button"
                className={`session-header__menu-item${activeView === 'consumption' ? ' session-header__menu-item--active' : ''}`}
                aria-pressed={activeView === 'consumption'}
                title={IMPLEMENTATION_MENU_TITLE}
                onClick={(): void => {
                  setIsMoreOpen(false);
                  onShowView('consumption');
                }}
              >
                <ReceiptIcon size={12} />
                {MENU_LABEL}
              </button>
            </Popover>
          )}
        </div>
      </div>
    </header>
  );
}
