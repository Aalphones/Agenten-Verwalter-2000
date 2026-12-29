import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { MouseEvent, ReactElement } from 'react';
import { useVirtualizer, type VirtualItem } from '@tanstack/react-virtual';
import { FileLinkSessionContext } from '@/components/FileLinkSessionContext';
import { ArtifactCard } from '@/features/artifacts/ArtifactCard';
import { AwaitedScriptLine } from '@/features/chat/AwaitedScriptLine';
import { BackgroundLine } from '@/features/chat/BackgroundLine';
import { buildBlocks, type ChatBlock } from '@/features/chat/buildBlocks';
import { ErrorBlock } from '@/features/chat/ErrorBlock';
import { HandoffBar } from '@/features/chat/HandoffBar';
import { PinnedUserMessage } from '@/features/chat/PinnedUserMessage';
import { lastAnswerSeq } from '@/features/chat/handoff';
import { QuestionBlock } from '@/features/chat/QuestionBlock';
import { TimeLabel } from '@/features/chat/TimeLabel';
import { TimeLine } from '@/features/chat/TimeLine';
import { buildTimeMarks, type BlockTime } from '@/features/chat/timeMarks';
import { NoticeBlock } from '@/features/notices/NoticeBlock';
import { customMatchers, lookFor } from '@/features/skins/figureLook';
import type { RunView } from '@/features/runs/runTexts';
import { useRunView } from '@/features/runs/useRunView';
import { formatElapsed, statusText } from '@/features/skins/statusText';
import { LONGRUN_SLOT } from '@/features/skins/slotCatalog';
import { statusFigureParts } from '@/features/skins/statusFigureParts';
import { useStatusFigure, type StatusFigure } from '@/features/skins/useStatusFigure';
import { SelectionMenu } from '@/features/side/SelectionMenu';
import { selectedChatText } from '@/features/side/selectionText';
import type { QuestionDraft, QuestionEntry } from '@/features/chat/questionDraft';
import { TextBlock } from '@/features/chat/TextBlock';
import { ThinkingBlock } from '@/features/chat/ThinkingBlock';
import { TodoList } from '@/features/chat/TodoList';
import { ToolGroup } from '@/features/chat/ToolGroup';
import { UserMessage } from '@/features/chat/UserMessage';
import { useQuestionAnswer, type QuestionAnswering } from '@/features/chat/useQuestionAnswer';
import { useQuestionKeys } from '@/features/chat/useQuestionKeys';
import { WorkingIndicator } from '@/features/chat/WorkingIndicator';
import { CloudActivityLine } from '@/features/chat/CloudActivityLine';
import { ENGINE_LABELS } from '@/lib/agentChoice';
import type { Artifact } from '@/lib/bindings/Artifact';
import type { ArtifactList } from '@/lib/bindings/ArtifactList';
import type { BackgroundItem } from '@/lib/bindings/BackgroundItem';
import type { ChatEntry } from '@/lib/bindings/ChatEntry';
import type { QuestionAnswer } from '@/lib/bindings/QuestionAnswer';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { SkinPack } from '@/lib/bindings/SkinPack';
import type { SlotLook } from '@/lib/bindings/SlotLook';
import type { SessionStatus } from '@/lib/bindings/SessionStatus';
import type { TodoItem } from '@/lib/bindings/TodoItem';
import { isTextTarget } from '@/lib/keyTargets';
import { useArtifactsStore } from '@/stores/artifacts';
import { useSessionsStore } from '@/stores/sessions';
import { useSkinsStore } from '@/stores/skins';
import './ChatTimeline.css';

const ESTIMATED_BLOCK_HEIGHT = 40;
const OVERSCAN = 8;
const FOCUS_ATTEMPTS = 30;
const SURFACE_PADDING_TOP = 20;
const SURFACE_PADDING_BOTTOM = 12;
const STICK_TO_BOTTOM_TOLERANCE = 24;
const LOAD_OLDER_THRESHOLD = 200;
const WORKING_KEY = 'working';

/** Schlüssel eines einzelnen Aufrufs in `expandedKeys`; Gruppen-Schlüssel kommen aus `buildBlocks`. */
function toolKey(toolUseId: string): string {
  return `tool:${toolUseId}`;
}
/** Solange der Agent arbeitet oder die Session leer ist, steht unter der Antwort kein „Weiter“-Knopf. */
const HANDOFF_HIDDEN_STATUSES: readonly SessionStatus[] = ['starting', 'running', 'new'];

interface ChatTimelineProps {
  session: SessionSummary;
  entries: readonly ChatEntry[];
  backgroundItems: readonly BackgroundItem[];
  /** Subagenten und Hintergrundprozesse nach `toolUseId`; ihre Werkzeug-Zeilen werden zu eigenen Zeilen. */
  backgroundByToolUseId: ReadonlyMap<string, BackgroundItem>;
  /** Dauer beendeter Befehle (ms) nach `toolUseId`. */
  durationByToolUseId: ReadonlyMap<string, number>;
  /** Für die Karten im Verlauf: Titel, Uhrzeit und ob die Datei noch da ist. */
  artifacts: ArtifactList | null;
  hasMore: boolean;
  loadingOlder: boolean;
  /** Satz zum gescheiterten Nachladen; steht über dem ältesten geladenen Eintrag. */
  olderError: string | null;
  onLoadOlder: () => void;
  /** Nimmt eine aus der Einstiegszeile angelegte Session in die Liste auf und wählt sie aus. */
  onSessionCreated: (created: SessionSummary) => void;
  /** „Automatisch weiter“ des Vorhabens (ADR 040). */
  autoHandoff: boolean;
  /** Höhe der Überlagerung oben (TL;DR) und unten (Eingabe); der Verlauf lässt so viel Platz frei. */
  topInset: number;
  bottomInset: number;
}

/** Das offene Rechtsklick-Menü: markierter Text und Mausposition in Fensterkoordinaten. */
interface SelectionMenuState {
  text: string;
  x: number;
  y: number;
}

interface LayoutMark {
  firstSeq: number | null;
  scrollHeight: number;
}

export function ChatTimeline({
  session,
  entries,
  backgroundItems,
  backgroundByToolUseId,
  durationByToolUseId,
  artifacts,
  hasMore,
  loadingOlder,
  olderError,
  onLoadOlder,
  onSessionCreated,
  autoHandoff,
  topInset,
  bottomInset,
}: ChatTimelineProps): ReactElement {
  const [containerHeight, setContainerHeight] = useState<number>(0);
  // Auf-/Zugeklappt lebt hier, nicht im Block: ein Block verlässt beim Scrollen das DOM.
  // Halbe Antworten liegen aus demselben Grund im Chat-Store (`questionDrafts`).
  const [expandedKeys, setExpandedKeys] = useState<ReadonlySet<string>>(() => new Set<string>());
  const [selectionMenu, setSelectionMenu] = useState<SelectionMenuState | null>(null);
  const isClaude: boolean = session.operatingMode === 'claude';
  const answering: QuestionAnswering = useQuestionAnswer(session.id);
  const scrollRef = useRef<HTMLDivElement>(null);
  const stickToBottomRef = useRef<boolean>(true);
  const layoutMarkRef = useRef<LayoutMark>({ firstSeq: null, scrollHeight: 0 });

  const answerSeq: number | null = useMemo(() => lastAnswerSeq(entries), [entries]);
  const showsHandoff: boolean =
    session.handoffLines.length > 0 && !HANDOFF_HIDDEN_STATUSES.includes(session.status);
  const blocks: ChatBlock[] = useMemo(
    () => buildBlocks(entries, backgroundByToolUseId, showsHandoff ? answerSeq : null),
    [entries, backgroundByToolUseId, showsHandoff, answerSeq],
  );
  const timeMarks: BlockTime[] = useMemo(() => buildTimeMarks(blocks, Date.now()), [blocks]);
  const isWorking: boolean = session.status === 'starting' || session.status === 'running';
  const activeFigures: SkinPack | null = useSkinsStore((state) => state.activeFigures);
  // Wartet die Session auf ein Skript, steht unter dem Verlauf die Zeile des Fachs „Warten“, mit und ohne Figurenpaket.
  const hasWaitLine: boolean = !isWorking && session.awaitedScript !== null;
  const count: number = blocks.length + (isWorking || hasWaitLine ? 1 : 0);

  // Die Warnung gilt dem React Compiler, den das Projekt nicht nutzt; die Bibliothek schreibt ADR 002 vor.
  // eslint-disable-next-line react-hooks/incompatible-library
  const virtualizer = useVirtualizer({
    count,
    getScrollElement: (): HTMLDivElement | null => scrollRef.current,
    estimateSize: (): number => ESTIMATED_BLOCK_HEIGHT,
    getItemKey: (index: number): string => blocks[index]?.key ?? WORKING_KEY,
    overscan: OVERSCAN,
    paddingStart: SURFACE_PADDING_TOP + topInset,
    paddingEnd: SURFACE_PADDING_BOTTOM + bottomInset,
    scrollPaddingStart: topInset,
  });
  const totalSize: number = virtualizer.getTotalSize();
  // Wenig Inhalt klebt unten: alle Blöcke rücken um den freien Platz nach unten.
  const bottomOffset: number = Math.max(0, containerHeight - totalSize);

  // Stabil, damit nicht jeder neue Eintrag alle Dateiverweise im Verlauf neu rendert.
  const linkSession = useMemo(
    () => ({ sessionId: session.id, projectId: session.projectId }),
    [session.id, session.projectId],
  );
  const lastErrorSeq: number | null = useMemo(() => findLastErrorSeq(entries), [entries]);
  const activeTodo: string | null = useMemo(() => findActiveTodoLabel(entries), [entries]);
  const customSlots = useMemo(() => customMatchers(activeFigures), [activeFigures]);
  const statusFigure: StatusFigure = useStatusFigure({
    entries,
    isWorking,
    thinkingSince: session.thinkingSince,
    custom: customSlots,
    runSince: isWorking ? (session.runningCommand?.startedAt ?? null) : null,
    hasLongrun: lookFor(activeFigures, LONGRUN_SLOT) !== null,
  });
  const statusLook: SlotLook | null =
    statusFigure.slot === null ? null : lookFor(activeFigures, statusFigure.slot);
  const run: RunView | null = useRunView(isWorking ? session.runningCommand : null);
  const statusLine: string = statusText({
    slot: statusFigure.slot,
    target: statusFigure.label,
    command: statusFigure.command,
    progress: run?.progressLabel ?? '',
    rest: run?.restLabel ?? '',
    textIndex: statusFigure.textIndex,
    roll: statusFigure.roll,
    look: statusLook,
    time: run === null ? '' : formatElapsed(run.elapsedSeconds),
  });
  const oldestOpenQuestion: QuestionEntry | null = useMemo(
    () => findOldestOpenQuestion(entries),
    [entries],
  );
  const lastUserIndex: number = useMemo(() => findLastUserBlockIndex(blocks), [blocks]);
  const lastUserBlock: ChatBlock | undefined = blocks[lastUserIndex];
  const lastUserStart: number | null = virtualizer.measurementsCache[lastUserIndex]?.start ?? null;
  // Sobald die Oberkante der letzten eigenen Nachricht unter die TL;DR rutscht, bleibt eine Kopie dort hängen.
  const pinnedText: string | null =
    lastUserBlock?.kind === 'entry' &&
    lastUserBlock.entry.kind === 'user' &&
    lastUserStart !== null &&
    lastUserStart + bottomOffset < (virtualizer.scrollOffset ?? 0) + topInset
      ? lastUserBlock.entry.text
      : null;

  useQuestionKeys(oldestOpenQuestion, answering);

  useEffect(() => {
    const element: HTMLDivElement | null = scrollRef.current;
    if (element === null) {
      return undefined;
    }
    const observer = new ResizeObserver((): void => {
      setContainerHeight(element.clientHeight);
    });
    observer.observe(element);
    return (): void => {
      observer.disconnect();
    };
  }, []);

  // Nach jeder Höhenänderung: vorn Angefügtes ausgleichen, sonst am Ende bleiben, wenn die Ansicht dort stand.
  useLayoutEffect(() => {
    const element: HTMLDivElement | null = scrollRef.current;
    if (element === null) {
      return;
    }
    const firstSeq: number | null = entries[0]?.seq ?? null;
    const previous: LayoutMark = layoutMarkRef.current;
    const isPrepended: boolean =
      previous.firstSeq !== null && firstSeq !== null && firstSeq < previous.firstSeq;
    if (stickToBottomRef.current) {
      element.scrollTop = element.scrollHeight;
    } else if (isPrepended) {
      element.scrollTop += element.scrollHeight - previous.scrollHeight;
    }
    layoutMarkRef.current = { firstSeq, scrollHeight: element.scrollHeight };
  }, [entries, totalSize, containerHeight]);

  // Füllt der Verlauf die Höhe nicht, gibt es kein Scrollen, das Älteres anstößt — dann gleich nachladen.
  // Nach einem Fehler nicht: sonst liefe die Wiederholung in einer Schleife; der nächste Versuch kommt vom Hochscrollen.
  useEffect(() => {
    if (
      hasMore &&
      !loadingOlder &&
      olderError === null &&
      containerHeight > 0 &&
      totalSize <= containerHeight
    ) {
      onLoadOlder();
    }
  }, [hasMore, loadingOlder, olderError, containerHeight, totalSize, onLoadOlder]);

  function handleScroll(): void {
    const element: HTMLDivElement | null = scrollRef.current;
    if (element === null) {
      return;
    }
    stickToBottomRef.current =
      element.scrollTop + element.clientHeight >= element.scrollHeight - STICK_TO_BOTTOM_TOLERANCE;
    if (element.scrollTop < LOAD_OLDER_THRESHOLD) {
      onLoadOlder();
    }
  }

  /** Ohne Auswahl, auf einem Link oder in einem Textfeld bleibt das Standardmenü. */
  function handleContextMenu(event: MouseEvent<HTMLDivElement>): void {
    const element: HTMLDivElement | null = scrollRef.current;
    if (element === null || isTextTarget(event.target) || isLinkTarget(event.target)) {
      return;
    }
    const text: string | null = selectedChatText(element);
    if (text === null) {
      return;
    }
    event.preventDefault();
    setSelectionMenu({ text, x: event.clientX, y: event.clientY });
  }

  function jumpToLastUserMessage(): void {
    const element: HTMLDivElement | null = scrollRef.current;
    if (element === null || lastUserStart === null) {
      return;
    }
    element.scrollTop = lastUserStart + bottomOffset - topInset;
  }

  function jumpToEntry(seq: number): void {
    const blockIndex: number = blocks.findIndex(
      (block: ChatBlock) => block.kind === 'entry' && block.entry.seq === seq,
    );
    if (blockIndex === -1) {
      return;
    }
    virtualizer.scrollToIndex(blockIndex, { align: 'start' });
    focusFirstMark(scrollRef.current, seq, FOCUS_ATTEMPTS);
  }

  /** `null`, sobald ein Text der Antwort nicht im geladenen Verlauf steht (Nachladen holt ihn später). */
  function countUnsourced(seqs: readonly number[]): number | null {
    let total = 0;
    for (const seq of seqs) {
      const entry: ChatEntry | undefined = entries.find(
        (candidate: ChatEntry) => candidate.seq === seq,
      );
      if (entry?.kind !== 'text') {
        return null;
      }
      total += entry.unsourced.length;
    }
    return total;
  }

  function toggleExpanded(key: string): void {
    setExpandedKeys((current: ReadonlySet<string>) => {
      const next = new Set<string>(current);
      if (!next.delete(key)) {
        next.add(key);
      }
      return next;
    });
  }

  function renderEntry(key: string, entry: Exclude<ChatEntry, { kind: 'tool' }>): ReactElement {
    switch (entry.kind) {
      case 'user':
        return (
          <UserMessage
            sessionId={session.id}
            text={entry.text}
            attachments={entry.attachments}
            skill={entry.skill}
            comments={entry.comments}
          />
        );
      case 'text':
        return (
          <>
            <TextBlock text={entry.text} unsourced={entry.unsourced} />
            {showsHandoff && entry.seq === answerSeq && (
              <HandoffBar
                projectId={session.projectId}
                sessionId={session.id}
                lines={session.handoffLines}
                onSessionCreated={onSessionCreated}
                autoHandoff={autoHandoff}
                autoState={session.autoHandoff}
              />
            )}
          </>
        );
      case 'thinking':
        return (
          <ThinkingBlock
            text={entry.text}
            seconds={entry.seconds}
            isExpanded={expandedKeys.has(key)}
            onToggle={(): void => {
              toggleExpanded(key);
            }}
          />
        );
      case 'todos':
        return <TodoList items={entry.items} />;
      case 'artifact': {
        const item: Artifact | undefined = findArtifact(artifacts, entry.file);
        return (
          <ArtifactCard
            file={entry.file}
            kind={entry.artifactKind}
            item={item}
            onOpen={(): void => {
              if (item === undefined) {
                return;
              }
              useArtifactsStore.getState().select(session.projectId, item.file);
              useSessionsStore.getState().showView('artifacts');
            }}
          />
        );
      }
      case 'question':
        return (
          <QuestionBlock
            entry={entry}
            agentName={ENGINE_LABELS[session.operatingMode]}
            draft={answering.draftFor(entry)}
            isSending={answering.isSending(entry)}
            showsComposerHint
            onPick={(questionIndex: number, optionIndex: number): void => {
              answering.pick(entry, questionIndex, optionIndex);
            }}
            onSubmit={(answer: QuestionAnswer): void => {
              answering.submit(entry, answer);
            }}
            onDraft={(next: QuestionDraft): void => {
              answering.storeDraft(entry, next);
            }}
          />
        );
      case 'notice':
        return (
          <NoticeBlock
            sessionId={session.id}
            notice={entry.notice}
            isExpanded={expandedKeys.has(key)}
            onToggle={(): void => {
              toggleExpanded(key);
            }}
            isClaude={isClaude}
            isFallbackActive={session.fallbackModel !== null}
            onJumpToEntry={jumpToEntry}
            countUnsourced={countUnsourced}
          />
        );
      case 'error':
        return (
          <ErrorBlock
            sessionId={session.id}
            title={entry.title}
            text={entry.text}
            canRestart={session.status === 'error' && entry.seq === lastErrorSeq}
            isLogOpen={expandedKeys.has(key)}
            onToggleLog={(): void => {
              toggleExpanded(key);
            }}
          />
        );
    }
  }

  /** Die Zeile unter dem Verlauf: Arbeit des Agenten oder, mit Figurenpaket, das Warten auf ein Skript. */
  function renderStatusLine(): ReactElement {
    if (!isWorking && session.awaitedScript !== null) {
      return <AwaitedScriptLine script={session.awaitedScript} pack={activeFigures} />;
    }
    const figureParts = statusFigureParts({
      pack: activeFigures,
      look: statusLook,
      run,
      stageKey: `${statusFigure.slot ?? ''}|${statusFigure.target}|${String(statusFigure.roll)}`,
    });
    return (
      <>
        <WorkingIndicator
          text={statusLine}
          calls={statusFigure.calls}
          todo={activeTodo}
          thinkingSeconds={statusFigure.thinkingSeconds}
          run={run}
          figure={figureParts.figure}
          rider={figureParts.rider}
        />
        {session.cloudActivity != null && (
          <CloudActivityLine activity={session.cloudActivity} sessionId={session.id} />
        )}
      </>
    );
  }

  /** Linie davor und Zeit am Block; fehlt dem Eintrag die Zeit (Bestand), steht dort nichts. */
  function renderTimeMark(
    mark: BlockTime | undefined,
    block: ChatBlock | undefined,
  ): ReactElement | null {
    if (mark === undefined || mark.at === null) {
      return null;
    }
    return (
      <>
        {mark.separator !== null && <TimeLine separator={mark.separator} />}
        {mark.showsTime && <TimeLabel at={mark.at} isUser={isUserBlock(block)} />}
      </>
    );
  }

  function renderBlock(block: ChatBlock | undefined): ReactElement {
    if (block === undefined) {
      return renderStatusLine();
    }
    if (block.kind === 'tools') {
      return (
        <ToolGroup
          sessionId={session.id}
          tools={block.tools}
          backgroundItems={backgroundItems}
          purpose={block.purpose}
          figures={activeFigures}
          customSlots={customSlots}
          durationByToolUseId={durationByToolUseId}
          isExpanded={expandedKeys.has(block.key)}
          onToggle={(): void => {
            toggleExpanded(block.key);
          }}
          isToolExpanded={(toolUseId: string): boolean => expandedKeys.has(toolKey(toolUseId))}
          onToggleTool={(toolUseId: string): void => {
            toggleExpanded(toolKey(toolUseId));
          }}
        />
      );
    }
    if (block.kind === 'background') {
      return (
        <BackgroundLine
          sessionId={session.id}
          item={block.item}
          isExpanded={expandedKeys.has(block.key)}
          onToggle={(): void => {
            toggleExpanded(block.key);
          }}
        />
      );
    }
    return renderEntry(block.key, block.entry);
  }

  return (
    <>
      <div
        ref={scrollRef}
        className="chat-timeline"
        role="log"
        aria-live="polite"
        aria-label="Verlauf"
        onScroll={handleScroll}
        onContextMenu={handleContextMenu}
      >
        {olderError !== null && (
          <p className="chat-timeline__older-error" style={{ marginTop: `${String(topInset)}px` }}>
            {olderError}
          </p>
        )}
        <FileLinkSessionContext.Provider value={linkSession}>
          <div
            className="chat-timeline__surface"
            style={{ height: `${String(Math.max(totalSize, containerHeight))}px` }}
          >
            {virtualizer.getVirtualItems().map((item: VirtualItem) => (
              <div
                key={item.key}
                ref={virtualizer.measureElement}
                data-index={item.index}
                className="chat-timeline__item"
                style={{ transform: `translateY(${String(item.start + bottomOffset)}px)` }}
              >
                <div
                  className={
                    isUserBlock(blocks[item.index])
                      ? 'chat-timeline__block chat-timeline__block--user'
                      : 'chat-timeline__block'
                  }
                  data-seq={blockSeq(blocks[item.index])}
                >
                  {renderTimeMark(timeMarks[item.index], blocks[item.index])}
                  {renderBlock(blocks[item.index])}
                </div>
              </div>
            ))}
          </div>
        </FileLinkSessionContext.Provider>
      </div>
      {pinnedText !== null && (
        <PinnedUserMessage text={pinnedText} top={topInset} onJump={jumpToLastUserMessage} />
      )}
      {selectionMenu !== null && (
        <SelectionMenu
          sessionId={session.id}
          operatingMode={session.operatingMode}
          text={selectionMenu.text}
          x={selectionMenu.x}
          y={selectionMenu.y}
          onClose={(): void => {
            setSelectionMenu(null);
          }}
        />
      )}
    </>
  );
}

function isUserBlock(block: ChatBlock | undefined): boolean {
  return block?.kind === 'entry' && block.entry.kind === 'user';
}

function blockSeq(block: ChatBlock | undefined): number | undefined {
  return block?.kind === 'entry' ? block.entry.seq : undefined;
}

/** Der Text wird erst nach dem Scrollen gerendert (virtualisierte Liste); darum ein paar Frames lang suchen. */
function focusFirstMark(root: HTMLElement | null, seq: number, attemptsLeft: number): void {
  const mark: HTMLElement | null | undefined = root?.querySelector<HTMLElement>(
    `[data-seq="${String(seq)}"] .unsourced`,
  );
  if (mark !== null && mark !== undefined) {
    mark.focus({ preventScroll: true });
    return;
  }
  if (attemptsLeft > 0) {
    requestAnimationFrame((): void => {
      focusFirstMark(root, seq, attemptsLeft - 1);
    });
  }
}

function findLastUserBlockIndex(blocks: readonly ChatBlock[]): number {
  for (let index = blocks.length - 1; index >= 0; index -= 1) {
    const block: ChatBlock | undefined = blocks[index];
    if (block?.kind === 'entry' && block.entry.kind === 'user') {
      return index;
    }
  }
  return -1;
}

function isLinkTarget(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && target.closest('a') !== null;
}

/** Windows unterscheidet bei Dateinamen nicht zwischen Groß- und Kleinschreibung. */
function findArtifact(artifacts: ArtifactList | null, file: string): Artifact | undefined {
  const wanted: string = file.toLowerCase();
  return artifacts?.items.find((item: Artifact) => item.file.toLowerCase() === wanted);
}

function findLastErrorSeq(entries: readonly ChatEntry[]): number | null {
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    const entry: ChatEntry | undefined = entries[index];
    if (entry?.kind === 'error') {
      return entry.seq;
    }
  }
  return null;
}

function findActiveTodoLabel(entries: readonly ChatEntry[]): string | null {
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    const entry: ChatEntry | undefined = entries[index];
    if (entry?.kind === 'todos') {
      const active: TodoItem | undefined = entry.items.find(
        (item: TodoItem) => item.state === 'active',
      );
      return active?.label ?? null;
    }
  }
  return null;
}

function findOldestOpenQuestion(entries: readonly ChatEntry[]): QuestionEntry | null {
  for (const entry of entries) {
    if (entry.kind === 'question' && entry.answer === null) {
      return entry;
    }
  }
  return null;
}
