import { useRef, useState } from 'react';
import type { ChangeEvent, KeyboardEvent, ReactElement, SubmitEvent } from 'react';
import { ModeMenu } from '@/components/ModeMenu';
import { AttachMenu } from '@/features/attachments/AttachMenu';
import { AttachmentRow } from '@/features/attachments/AttachmentRow';
import { useAttachmentInput } from '@/features/attachments/useAttachmentInput';
import { CommandMenu } from '@/features/chat/CommandMenu';
import { applySkillToDraft } from '@/features/chat/commandMenuRows';
import type { CommandRow } from '@/features/chat/commandMenuRows';
import { useCommandMenu } from '@/features/chat/useCommandMenu';
import {
  agentModelEffort,
  agentModelEfforts,
  selectedAgentModel,
} from '@/features/agentmodels/agentModels';
import { useAgentModels } from '@/features/agentmodels/useAgentModels';
import { RepositoryPicker } from '@/features/repositories/RepositoryPicker';
import { LiveModelPicker } from '@/features/sessions/LiveModelPicker';
import { useModelProviders } from '@/features/sessions/useModelProviders';
import { useProviderCatalog } from '@/features/sessions/useProviderCatalog';
import { VoiceButton } from '@/features/voice/VoiceButton';
import {
  choiceLabel,
  choiceParts,
  cloudEffort,
  hasEffort,
  isTranslatorMode,
  NOTE_BEFORE_START,
} from '@/lib/agentChoice';
import type { AgentChoice } from '@/lib/agentChoice';
import type { Attachment } from '@/lib/bindings/Attachment';
import type { CommandError } from '@/lib/bindings/CommandError';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { Effort } from '@/lib/bindings/Effort';
import type { Mode } from '@/lib/bindings/Mode';
import type { ProjectCreated } from '@/lib/bindings/ProjectCreated';
import type { Settings } from '@/lib/bindings/Settings';
import { discardAttachment } from '@/lib/attachments';
import {
  CODEX_NOT_FOUND_MESSAGE,
  GEMINI_NOT_FOUND_MESSAGE,
  effortLabel,
  modeOption,
  repositoryCountLabel,
} from '@/lib/labels';
import { createProject } from '@/lib/projects';
import { NEW_SESSION_KEY, useAttachmentsStore } from '@/stores/attachments';
import { useClaudeModelCatalog } from '@/stores/claudeModels';
import { useSessionsStore } from '@/stores/sessions';
import type { NewSessionPrefill } from '@/stores/sessions';
import { useSettingsStore } from '@/stores/settings';
import { NEW_SESSION_OWNER, useVoiceStore } from '@/stores/voice';
import './NewSession.css';

const CLAUDE_NOT_FOUND_MESSAGE =
  'Claude-Kommandozeile nicht gefunden. Installiere Claude Code oder setze VERWALTER_CLAUDE_PATH auf den Pfad zu claude.exe.';

const GIT_NOT_FOUND_MESSAGE =
  'Git nicht gefunden. Installiere Git für Windows und starte die App neu.';

const NO_ATTACHMENTS: Attachment[] = [];
const NO_AGENT_MODELS: readonly AgentModel[] = [];

type OpenMenu = 'model' | 'mode' | 'plus' | 'command' | null;

interface NewSessionProps {
  onCreated: (created: ProjectCreated) => void;
  onCancel: () => void;
}

export function NewSession({ onCreated, onCancel }: NewSessionProps): ReactElement {
  // Vorbelegung aus einer Einstiegszeile (ADR 040), einmal je Öffnen des Dialogs gelesen.
  const [prefill] = useState<NewSessionPrefill | null>(
    () => useSessionsStore.getState().newSessionPrefill,
  );
  const [text, setText] = useState<string>(prefill?.task ?? '');
  const [pickedAgent, setPickedAgent] = useState<AgentChoice | null>(null);
  const settings: Settings | null = useSettingsStore((state) => state.settings);
  // Bis zur ersten eigenen Wahl folgt der Startwert den Einstellungen, auch wenn sie erst später laden.
  const choice: AgentChoice = pickedAgent ?? startChoice(settings, prefill);
  // Startwerte aus den Einstellungen; sind sie noch nicht geladen, gelten die eingebauten Standardwerte.
  const [effort, setEffort] = useState<Effort>(
    () => useSettingsStore.getState().settings?.defaultEffort ?? 'high',
  );
  const [mode, setMode] = useState<Mode>(
    () => useSettingsStore.getState().settings?.defaultMode ?? 'auto',
  );
  const [repositoryIds, setRepositoryIds] = useState<string[]>(prefill?.repositoryIds ?? []);
  const [openMenu, setOpenMenu] = useState<OpenMenu>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [isStarting, setIsStarting] = useState<boolean>(false);
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const pending: Attachment[] = useAttachmentsStore(
    (state) => state.pending[NEW_SESSION_KEY] ?? NO_ATTACHMENTS,
  );
  const removeAttachment = useAttachmentsStore((state) => state.remove);
  const hasTranslator: boolean = isTranslatorMode(choice.operatingMode);
  const agentModels = useAgentModels(choice.operatingMode, hasTranslator);
  const claudeModels = useClaudeModelCatalog();
  const modelList: readonly AgentModel[] = agentModels.models?.models ?? NO_AGENT_MODELS;
  const chosenAgentModel: AgentModel | null = selectedAgentModel(modelList, choice.agentModel);
  const providers = useModelProviders(choice.cloudChoice !== null);
  const catalog = useProviderCatalog(choice.cloudChoice?.providerId ?? null);
  const cloudModel = catalog?.models.find(({ id }) => id === choice.cloudChoice?.modelId);
  const provider = providers?.find(({ id }) => id === choice.cloudChoice?.providerId);
  const cloudMissing = choice.cloudChoice !== null && providers !== null && provider === undefined;
  const cloudModelName: string | undefined = cloudModel?.name ?? undefined;
  const shownAgent = choiceParts(choice, modelList, claudeModels, cloudModelName);
  const shownEffort: Effort = hasTranslator
    ? agentModelEffort(chosenAgentModel, effort)
    : cloudEffort(cloudModel, effort);
  const efforts =
    choice.cloudChoice === null
      ? agentModelEfforts(chosenAgentModel)
      : (cloudModel?.reasoningEfforts ?? []);
  const showEffort = hasEffort(choice.operatingMode, choice.cloudChoice);
  const effortText: string | null = showEffort ? effortLabel(shownEffort) : null;
  const modelButtonLabel = `Modell: ${shownAgent.engine} · ${shownAgent.model}${
    effortText === null ? '' : `, Denkaufwand ${effortText}`
  }`;

  // Während des Diktats wächst der Text an der Stelle des Cursors: Tippen und Starten würden sie verschieben.
  const isDictating: boolean = useVoiceStore(
    (state) => state.owner === NEW_SESSION_OWNER && state.phase !== 'idle',
  );
  const canStart: boolean = text.trim() !== '' && !isStarting && !isDictating && !cloudMissing;
  const currentMode = modeOption(mode);

  const { openPicker, handlePaste, isDragging } = useAttachmentInput({
    key: NEW_SESSION_KEY,
    enabled: !isStarting,
    onError: setErrorMessage,
  });
  const commandMenu = useCommandMenu({
    draft: text,
    isButtonOpen: openMenu === 'command',
    isSuppressed: isStarting || openMenu !== null,
    buttonScope: 'skills',
    slashScope: 'skills',
    skillSource: { repositoryIds, operatingMode: choice.operatingMode },
    session: null,
  });

  function closeMenu(): void {
    setOpenMenu(null);
  }

  function preselectAgent(next: AgentChoice, pickedEffort?: Effort): void {
    setPickedAgent(next);
    if (pickedEffort !== undefined) setEffort(pickedEffort);
  }

  function changeAgent(next: AgentChoice, pickedEffort?: Effort): void {
    preselectAgent(next, pickedEffort);
    closeMenu();
  }

  function toggleMenu(menu: 'model' | 'mode' | 'plus' | 'command'): void {
    if (menu === 'command' && openMenu !== 'command') {
      commandMenu.resetFilter();
    }
    setOpenMenu(openMenu === menu ? null : menu);
  }

  function closeCommandMenu(): void {
    if (openMenu === 'command') {
      setOpenMenu(null);
    }
    commandMenu.dismissSlash();
  }

  function pickRow(row: CommandRow): void {
    closeCommandMenu();
    if (row.kind === 'skill') {
      setText(applySkillToDraft(text, row.skill.name));
      inputRef.current?.focus();
    }
  }

  function pickFromPlusMenu(): void {
    closeMenu();
    openPicker();
  }

  function start(): void {
    if (!canStart) {
      return;
    }
    setIsStarting(true);
    setErrorMessage(null);
    const attachmentIds: string[] = pending.map((attachment: Attachment) => attachment.id);
    createProject(
      text.trim(),
      attachmentIds,
      repositoryIds,
      choice.model,
      choice.agentModel,
      choice.operatingMode,
      choice.localModel,
      choice.cloudChoice,
      choice.cloudChoice === null ? effort : shownEffort,
      mode,
    )
      .then((created: ProjectCreated) => {
        // Die Dateien liegen jetzt im Workspace des Vorhabens.
        useAttachmentsStore.getState().clear(NEW_SESSION_KEY);
        onCreated(created);
      })
      .catch((reason: unknown) => {
        setErrorMessage(describeStartError(reason));
        setIsStarting(false);
      });
  }

  function cancel(): void {
    for (const attachment of pending) {
      discardAttachment(attachment.id).catch(() => undefined);
    }
    useAttachmentsStore.getState().clear(NEW_SESSION_KEY);
    onCancel();
  }

  function handleSubmit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    start();
  }

  function handleTextKeyDown(event: KeyboardEvent<HTMLTextAreaElement>): void {
    if (commandMenu.handleSlashKeyDown(event, pickRow)) {
      return;
    }
    if (event.key === 'Enter' && event.ctrlKey) {
      event.preventDefault();
      start();
      return;
    }
    if (event.key.toLowerCase() === 'u' && event.ctrlKey) {
      event.preventDefault();
      openPicker();
    }
  }

  return (
    <div className="new-session">
      <header className="new-session__header">
        <h1 className="new-session__title">Neues Vorhaben</h1>
      </header>
      <form className="new-session__form" onSubmit={handleSubmit}>
        <section className="new-session__section">
          <label className="new-session__heading" htmlFor="new-session-task">
            <span className="new-session__step">1</span>
            Was soll erledigt werden?
          </label>
          <div className={`new-session__box${isDragging ? ' new-session__box--dragging' : ''}`}>
            {pending.length > 0 && (
              <AttachmentRow
                attachments={pending}
                size="input"
                onRemove={(attachmentId: string): void => {
                  removeAttachment(NEW_SESSION_KEY, attachmentId);
                }}
              />
            )}
            <div className="new-session__input-row">
              <textarea
                id="new-session-task"
                ref={inputRef}
                className="new-session__task"
                rows={4}
                autoFocus
                readOnly={isDictating}
                placeholder="z. B. OAuth Login für Backend und Frontend implementieren. Den bestehenden Session-Mechanismus weiterverwenden."
                value={text}
                onChange={(event: ChangeEvent<HTMLTextAreaElement>): void => {
                  setText(event.target.value);
                }}
                onKeyDown={handleTextKeyDown}
                onPaste={handlePaste}
              />
              <VoiceButton
                owner={NEW_SESSION_OWNER}
                inputRef={inputRef}
                getValue={(): string => text}
                setValue={setText}
                onError={setErrorMessage}
                setupPlacement="below"
                disabled={isStarting}
              />
            </div>
            <div className="new-session__bar">
              <div className="new-session__anchor">
                <button
                  type="button"
                  className="new-session__icon-button"
                  aria-haspopup="dialog"
                  aria-expanded={openMenu === 'plus'}
                  aria-label="Bilder und Dateien hinzufügen"
                  title="Bilder und Dateien hinzufügen"
                  disabled={isStarting}
                  onClick={(): void => {
                    toggleMenu('plus');
                  }}
                >
                  <PlusIcon />
                </button>
                {openMenu === 'plus' && (
                  <AttachMenu placement="below" onPick={pickFromPlusMenu} onClose={closeMenu} />
                )}
              </div>
              <button
                type="button"
                className="new-session__icon-button"
                aria-haspopup="dialog"
                aria-expanded={openMenu === 'command'}
                aria-label="Befehle und Skills"
                title="Befehle und Skills"
                disabled={isStarting}
                onClick={(): void => {
                  toggleMenu('command');
                }}
              >
                <SlashIcon />
              </button>
              <span className="new-session__hint">
                Bilder und Dateien hineinziehen oder einfügen. Mit / startest du direkt mit einem
                Skill.
              </span>
            </div>
            {commandMenu.isOpen && (
              <CommandMenu
                sections={commandMenu.sections}
                highlighted={commandMenu.highlighted}
                onHighlight={commandMenu.setHighlighted}
                onPick={(row: CommandRow): void => {
                  commandMenu.pick(row, pickRow);
                }}
                showFilter={commandMenu.showFilter}
                filter={commandMenu.filter}
                onFilterChange={commandMenu.setFilter}
                onNavigationKey={(event: KeyboardEvent<HTMLElement>): boolean =>
                  commandMenu.handleNavigationKey(event, pickRow)
                }
                onClose={closeCommandMenu}
                session={null}
                onEffortChange={setEffort}
                isSkillsOnly
                placement="below"
              />
            )}
          </div>
          <p className="new-session__note">
            Der erste Satz wird zum Namen des Vorhabens und seiner ersten Session (später per
            Rechtsklick änderbar), der ganze Text samt Anhängen zur ersten Nachricht an den Agenten.
          </p>
        </section>
        <RepositoryPicker selectedIds={repositoryIds} onChange={setRepositoryIds} />
        <section className="new-session__section new-session__section--agent">
          <div className="new-session__heading">
            <span className="new-session__step">3</span>
            Agent
          </div>
          <div className="new-session__pickers">
            <div className="model-picker__anchor">
              <button
                type="button"
                className="new-session__model"
                aria-haspopup="dialog"
                aria-expanded={openMenu === 'model'}
                aria-label={modelButtonLabel}
                onClick={(): void => {
                  toggleMenu('model');
                }}
              >
                <span className="new-session__engine">{shownAgent.engine} ·</span>
                {shownAgent.model}
                {effortText !== null && <span className="new-session__effort">{effortText}</span>}
              </button>
              {openMenu === 'model' && (
                <LiveModelPicker
                  place="new"
                  value={choice}
                  lockedMode={null}
                  onChange={changeAgent}
                  onPreselect={preselectAgent}
                  effort={effort}
                  onClose={closeMenu}
                  placement="below"
                  align="start"
                  note={NOTE_BEFORE_START}
                />
              )}
            </div>
            <div className="new-session__anchor">
              <button
                type="button"
                className="new-session__mode"
                aria-haspopup="dialog"
                aria-expanded={openMenu === 'mode'}
                aria-label={`Modus: ${currentMode.label}`}
                onClick={(): void => {
                  toggleMenu('mode');
                }}
              >
                <span className="new-session__mode-icon">{currentMode.icon}</span>
                {currentMode.label}
              </button>
              {openMenu === 'mode' && (
                <ModeMenu
                  mode={mode}
                  effort={shownEffort}
                  onModeChange={setMode}
                  onEffortChange={setEffort}
                  onClose={closeMenu}
                  placement="below"
                  showEffort={showEffort}
                  efforts={efforts}
                  modelName={cloudModelName ?? choice.cloudChoice?.modelId}
                />
              )}
            </div>
          </div>
        </section>
        <div className="new-session__footer">
          <button type="submit" className="new-session__start" disabled={!canStart}>
            Vorhaben starten
          </button>
          <button type="button" className="new-session__cancel" onClick={cancel}>
            Abbrechen
          </button>
          <span className="new-session__summary">
            {isStarting && repositoryIds.length > 0
              ? 'Session wird angelegt …'
              : `${repositoryCountLabel(repositoryIds.length)} · ${choiceLabel(choice, modelList, claudeModels, cloudModelName)} · ${currentMode.label}`}
          </span>
        </div>
        {cloudMissing && (
          <p role="status">Der gewählte Cloud-Anbieter wurde entfernt. Wähle ein neues Ziel.</p>
        )}
        {errorMessage !== null && (
          <p className="new-session__error" role="alert">
            {errorMessage}
          </p>
        )}
      </form>
    </div>
  );
}

/** Die Wahl, mit der das Formular beginnt; eine Einstiegszeile bringt ihr Claude-Modell mit. */
function startChoice(settings: Settings | null, prefill: NewSessionPrefill | null): AgentChoice {
  return {
    operatingMode: settings?.defaultOperatingMode ?? 'claude',
    model: prefill?.model ?? settings?.defaultModel ?? 'sonnet',
    agentModel: settings?.defaultAgentModel ?? null,
    localModel: settings?.defaultLocalModel ?? null,
    cloudChoice: null,
  };
}

function isCommandError(reason: unknown): reason is CommandError {
  return typeof reason === 'object' && reason !== null && 'kind' in reason;
}

function describeStartError(reason: unknown): string {
  if (isCommandError(reason)) {
    switch (reason.kind) {
      case 'claudeNotFound':
        return CLAUDE_NOT_FOUND_MESSAGE;
      case 'geminiNotFound':
        return GEMINI_NOT_FOUND_MESSAGE;
      case 'codexNotFound':
        return CODEX_NOT_FOUND_MESSAGE;
      case 'gitNotFound':
        return GIT_NOT_FOUND_MESSAGE;
      case 'repositoryMissing':
        return `Repository nicht gefunden: ${reason.message}. Entferne es aus der Liste oder stelle den Ordner wieder her.`;
      case 'git':
        return `Repository konnte nicht gelesen werden — ${reason.message}`;
      default:
        break;
    }
  }
  if (typeof reason === 'object' && reason !== null && 'message' in reason) {
    return `Session konnte nicht starten: ${String(reason.message)}`;
  }
  return `Session konnte nicht starten: ${String(reason)}`;
}

function PlusIcon(): ReactElement {
  return (
    <svg
      width="15"
      height="15"
      viewBox="0 0 14 14"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <path d="M7 2v10M2 7h10" />
    </svg>
  );
}

function SlashIcon(): ReactElement {
  return (
    <svg
      width="15"
      height="15"
      viewBox="0 0 14 14"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.3"
      strokeLinecap="round"
      aria-hidden="true"
    >
      <rect x="1.5" y="1.5" width="11" height="11" rx="2" />
      <path d="M8.6 4 5.4 10" />
    </svg>
  );
}
