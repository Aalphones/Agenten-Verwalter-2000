import { useCallback, useRef, useState, type ReactElement } from 'react';
import type { ConsumptionReceipt } from '@/lib/bindings/ConsumptionReceipt';
import { ConsumptionCurve } from './ConsumptionCurve';
import {
  AgentsIcon,
  CurveIcon,
  GearIcon,
  OverviewIcon,
  ReceiptIcon,
  RepeatIcon,
  SplitIcon,
  TopIcon,
} from './ConsumptionIcons';
import { ConsumptionOverview } from './ConsumptionOverview';
import { ConsumptionOwnRuns } from './ConsumptionOwnRuns';
import { ConsumptionRepeated } from './ConsumptionRepeated';
import { ConsumptionSubagents } from './ConsumptionSubagents';
import { ConsumptionThemes } from './ConsumptionThemes';
import { ConsumptionTopBlocks } from './ConsumptionTopBlocks';
import {
  CLOSE_LABEL,
  CLOSE_TITLE,
  CONSUMPTION_TITLE,
  CURVE_HEADING,
  ERROR_TITLE,
  LOADING_TEXT,
  LOADING_TITLE,
  RECALCULATE_LABEL,
  RECALCULATE_TITLE,
  SECTION_CURVE,
  SECTION_OVERVIEW,
  SECTION_OWN_RUNS,
  SECTION_REPEATED,
  SECTION_SUBAGENTS,
  SECTION_THEMES,
  SECTION_TOP,
  THEMES_HEADING,
  TOC_LABEL,
  calledText,
  computedText,
} from './consumptionTexts';
import { formatClock } from './formatConsumption';
import { useConsumption } from './useConsumption';
import './ConsumptionView.css';

const SECTION_ID_PREFIX = 'consumption-section-';
const ACTIVE_OFFSET = 72;

type SectionKey = 'overview' | 'themes' | 'curve' | 'top' | 'repeated' | 'subagents' | 'own';

interface SectionEntry {
  key: SectionKey;
  label: string;
  icon: ReactElement;
}

function sectionsOf(receipt: ConsumptionReceipt): SectionEntry[] {
  const sections: SectionEntry[] = [
    { key: 'overview', label: SECTION_OVERVIEW, icon: <OverviewIcon /> },
    { key: 'themes', label: SECTION_THEMES, icon: <SplitIcon /> },
    { key: 'curve', label: SECTION_CURVE, icon: <CurveIcon /> },
    { key: 'top', label: SECTION_TOP, icon: <TopIcon /> },
  ];
  if (receipt.repeated.length > 0) {
    sections.push({ key: 'repeated', label: SECTION_REPEATED, icon: <RepeatIcon /> });
  }
  if (receipt.subagents.length > 0) {
    sections.push({ key: 'subagents', label: SECTION_SUBAGENTS, icon: <AgentsIcon /> });
  }
  if (receipt.ownRuns.length > 0) {
    sections.push({ key: 'own', label: SECTION_OWN_RUNS, icon: <GearIcon /> });
  }
  return sections;
}

function sectionBody(key: SectionKey, receipt: ConsumptionReceipt): ReactElement {
  switch (key) {
    case 'overview':
      return <ConsumptionOverview receipt={receipt} />;
    case 'themes':
      return <ConsumptionThemes themes={receipt.themes} total={receipt.usd} />;
    case 'curve':
      return <ConsumptionCurve receipt={receipt} />;
    case 'top':
      return <ConsumptionTopBlocks receipt={receipt} />;
    case 'repeated':
      return <ConsumptionRepeated receipt={receipt} />;
    case 'subagents':
      return <ConsumptionSubagents receipt={receipt} />;
    case 'own':
      return <ConsumptionOwnRuns ownRuns={receipt.ownRuns} totalUsd={receipt.usd} />;
  }
}

function sectionHeading(entry: SectionEntry): string {
  if (entry.key === 'themes') {
    return THEMES_HEADING;
  }
  if (entry.key === 'curve') {
    return CURVE_HEADING;
  }
  return entry.label;
}

interface ConsumptionViewProps {
  sessionId: string;
  isRunning: boolean;
  onClose: () => void;
}

export function ConsumptionView({
  sessionId,
  isRunning,
  onClose,
}: ConsumptionViewProps): ReactElement {
  const { receipt, error, isLoading, recalculate } = useConsumption(sessionId, isRunning);
  const scrollRef = useRef<HTMLDivElement>(null);
  const [activeKey, setActiveKey] = useState<SectionKey>('overview');

  const sections: SectionEntry[] = receipt === null ? [] : sectionsOf(receipt);

  const updateActive = useCallback((): void => {
    const container: HTMLDivElement | null = scrollRef.current;
    if (container === null) {
      return;
    }
    const nodes: HTMLElement[] = Array.from(
      container.querySelectorAll<HTMLElement>('[data-section]'),
    );
    const reached: HTMLElement[] = nodes.filter(
      (node: HTMLElement): boolean =>
        node.offsetTop - container.offsetTop <= container.scrollTop + ACTIVE_OFFSET,
    );
    const last: HTMLElement | undefined = reached[reached.length - 1];
    if (last !== undefined) {
      setActiveKey(last.dataset['section'] as SectionKey);
    }
  }, []);

  const jumpTo = (key: SectionKey): void => {
    const node: HTMLElement | null = document.getElementById(`${SECTION_ID_PREFIX}${key}`);
    if (node !== null) {
      node.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  };

  function renderState(): ReactElement | null {
    if (isLoading) {
      return (
        <div className="consumption__state" role="status">
          <span className="consumption__spinner" aria-hidden="true" />
          <div>
            <div className="consumption__state-title">{LOADING_TITLE}</div>
            <div className="consumption__state-text">{LOADING_TEXT}</div>
          </div>
        </div>
      );
    }
    if (error !== null) {
      return (
        <div className="consumption__state consumption__state--error" role="alert">
          <div>
            <div className="consumption__state-title">{ERROR_TITLE}</div>
            <div className="consumption__state-text">{error}</div>
          </div>
          <button type="button" className="consumption__button" onClick={recalculate}>
            {RECALCULATE_LABEL}
          </button>
        </div>
      );
    }
    return null;
  }

  function renderStand(data: ConsumptionReceipt): ReactElement {
    if (isRunning) {
      const lastCall: number = data.curve[data.curve.length - 1]?.index ?? data.calls;
      return (
        <span className="consumption__stand consumption__stand--live">
          <span className="consumption__live-dot" aria-hidden="true" />
          {calledText(lastCall)}
        </span>
      );
    }
    return <span className="consumption__stand">{computedText(formatClock(data.computedAt))}</span>;
  }

  const state: ReactElement | null = renderState();
  // Fehlt der markierte Abschnitt nach einer Neuberechnung, gilt der erste.
  let shownKey: SectionKey = activeKey;
  if (
    sections.length > 0 &&
    !sections.some((entry: SectionEntry): boolean => entry.key === activeKey)
  ) {
    shownKey = sections[0]?.key ?? 'overview';
  }

  return (
    <div className="consumption" ref={scrollRef} onScroll={updateActive}>
      <header className="consumption__head">
        <h1 className="consumption__title">
          <ReceiptIcon size={14} />
          {CONSUMPTION_TITLE}
        </h1>
        {receipt === null ? null : renderStand(receipt)}
        <span className="consumption__head-gap" />
        <button
          type="button"
          className="consumption__button"
          title={RECALCULATE_TITLE}
          onClick={recalculate}
        >
          {RECALCULATE_LABEL}
        </button>
        <button type="button" className="consumption__button" title={CLOSE_TITLE} onClick={onClose}>
          {CLOSE_LABEL}
        </button>
      </header>
      {state}
      {receipt === null || isLoading ? null : (
        <div className="consumption__layout">
          <nav className="consumption__toc" aria-label={TOC_LABEL}>
            {sections.map((entry: SectionEntry): ReactElement => (
              <button
                key={entry.key}
                type="button"
                className="consumption__toc-link"
                aria-current={shownKey === entry.key ? 'true' : undefined}
                title={entry.label}
                onClick={(): void => {
                  jumpTo(entry.key);
                }}
              >
                {entry.icon}
                <span className="consumption__toc-label">{entry.label}</span>
              </button>
            ))}
          </nav>
          <div className="consumption__sections">
            {sections.map((entry: SectionEntry): ReactElement => (
              <section
                key={entry.key}
                id={`${SECTION_ID_PREFIX}${entry.key}`}
                data-section={entry.key}
                className="consumption__section"
              >
                <h2 className="consumption__heading">{sectionHeading(entry)}</h2>
                {sectionBody(entry.key, receipt)}
              </section>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
