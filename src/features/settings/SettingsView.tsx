import { revealItemInDir } from '@tauri-apps/plugin-opener';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { ReactElement } from 'react';
import { ModeMenu } from '@/components/ModeMenu';
import { Slider } from '@/components/Slider';
import { Switch } from '@/components/Switch';
import { AccountRow } from '@/features/account/AccountRow';
import { runningSessionCount } from '@/features/appupdate/appUpdateTexts';
import { AppVersionRow } from '@/features/appupdate/AppVersionRow';
import { CodexAccountRow } from '@/features/codexaccount/CodexAccountRow';
import { CliVersionRow } from '@/features/cliupdate/CliVersionRow';
import { CodexVersionRow } from '@/features/cliupdate/CodexVersionRow';
import { GeminiAccountRow } from '@/features/geminiaccount/GeminiAccountRow';
import { GeminiVersionRow } from '@/features/cliupdate/GeminiVersionRow';
import { RetentionPreviewLine } from '@/features/retention/RetentionPreviewLine';
import { agentModelEfforts, selectedAgentModel } from '@/features/agentmodels/agentModels';
import { useAgentModels } from '@/features/agentmodels/useAgentModels';
import { LibraryMirrorRow } from '@/features/environment/LibraryMirrorRow';
import { useEnvironmentCheck } from '@/features/environment/useEnvironment';
import { IdleRetireRow } from '@/features/memory/IdleRetireRow';
import { SETTING_OFF_TEXT, SETTING_ON_TEXT } from '@/features/sessions-overview/overviewTexts';
import { LibraryDirRow } from '@/features/vault/LibraryDirRow';
import { LibrarySearchRow } from '@/features/vault/LibrarySearchRow';
import { useAgentAvailability } from '@/features/sessions/useAgentAvailability';
import { SkinPackEditor } from '@/features/skins/SkinPackEditor';
import { SkinSettingRow } from '@/features/skins/SkinSettingRow';
import { ensureVera } from '@/features/skins/unlockVera';
import { useKonami } from '@/features/skins/useKonami';
import { useSkinPacks } from '@/features/skins/useSkinPacks';
import { ColorSchemeSegment } from '@/features/settings/ColorSchemeSegment';
import { DefaultModelRow } from '@/features/settings/DefaultModelRow';
import { ModelProvidersRow } from '@/features/settings/ModelProvidersRow';
import { CloudLimitsRow } from '@/features/settings/CloudLimitsRow';
import { NotePlacementSegment } from '@/features/settings/NotePlacementSegment';
import { TerminalPlacementSegment } from '@/features/settings/TerminalPlacementSegment';
import { AutoStartBrakeSegment } from '@/features/settings/AutoStartBrakeSegment';
import { SelectButton } from '@/features/settings/SelectButton';
import { SettingRow } from '@/features/settings/SettingRow';
import { SettingsNav } from '@/features/settings/SettingsNav';
import { SettingsSearchContext } from '@/features/settings/SettingsSearchContext';
import { SettingsSearchField } from '@/features/settings/SettingsSearchField';
import {
  groupEntries,
  initialCategory,
  SETTINGS_CATEGORIES,
  shownEntries,
} from '@/features/settings/settingsCatalog';
import { countByCategory, searchEntries, searchTerms } from '@/features/settings/settingsSearch';
import type {
  SettingEntry,
  SettingGroup,
  SettingId,
  SettingsCategory,
  SettingsCategoryId,
  ShownContext,
} from '@/features/settings/settingsCatalog';
import { useCategoryAttention } from '@/features/settings/useCategoryAttention';
import { useSettingsUpdate } from '@/features/settings/useSettingsUpdate';
import type { AgentAvailability } from '@/lib/bindings/AgentAvailability';
import type { AgentModel } from '@/lib/bindings/AgentModel';
import type { OperatingMode } from '@/lib/bindings/OperatingMode';
import { isTranslatorMode } from '@/lib/agentChoice';
import type { Effort } from '@/lib/bindings/Effort';
import type { Mode } from '@/lib/bindings/Mode';
import type { SessionSummary } from '@/lib/bindings/SessionSummary';
import type { Settings } from '@/lib/bindings/Settings';
import type { SettingsOverview } from '@/lib/bindings/SettingsOverview';
import { commandErrorText } from '@/lib/errors';
import { effortLabel, modeOption } from '@/lib/labels';
import { useSettingsStore } from '@/stores/settings';
import { useSettingsNavStore } from '@/stores/settingsNav';
import { useSkinsStore } from '@/stores/skins';
import './SettingsView.css';

const NO_AGENT_MODELS: readonly AgentModel[] = [];

type OpenMenu = 'model' | 'mode' | null;

interface SettingsViewProps {
  /** Alle Sessions; ein Update des Verwalters unterbricht die laufenden. */
  sessions: readonly SessionSummary[];
  overview: SettingsOverview | null;
  loadError: string | null;
  onReload: () => void;
}

export function SettingsView({
  sessions,
  overview,
  loadError,
  onReload,
}: SettingsViewProps): ReactElement {
  const [openMenu, setOpenMenu] = useState<OpenMenu>(null);
  const [revealError, setRevealError] = useState<string | null>(null);
  const storedSettings: Settings | null = useSettingsStore((state) => state.settings);
  const storedCategory: SettingsCategoryId | null = useSettingsNavStore((state) => state.category);
  const setStoredCategory = useSettingsNavStore((state) => state.setCategory);
  // Die Seite wird bei jedem Öffnen der Einstellungen eingehängt: das ist das Prüfen beim Öffnen.
  useEnvironmentCheck();
  const attention = useCategoryAttention();
  const [category, setCategory] = useState<SettingsCategoryId>(() =>
    initialCategory(attention, storedCategory),
  );
  const [query, setQuery] = useState<string>('');
  const contentRef = useRef<HTMLDivElement>(null);
  const isScrollingToRef = useRef<boolean>(false);
  const scrollLockRef = useRef<number | undefined>(undefined);
  const hasScrolledToStartRef = useRef<boolean>(false);
  const { save, error: saveError } = useSettingsUpdate();
  const skinPacks = useSkinPacks();
  const editingPackId: string | null = useSkinsStore((state) => state.editingPackId);

  const settings: Settings | null = storedSettings ?? overview?.settings ?? null;
  useKonami(
    settings?.skinEasterEggs === true && (category === 'skins' || editingPackId !== null),
    (): void => {
      ensureVera()
        .then((id: string) => save({ kind: 'skinFigures', value: id }))
        .catch((reason: unknown) => {
          console.error('Easter Egg „Vera“ nicht angelegt', reason);
        });
    },
  );
  const defaultMode: OperatingMode = settings?.defaultOperatingMode ?? 'claude';
  const agentModels = useAgentModels(defaultMode, isTranslatorMode(defaultMode));
  const availability: AgentAvailability = useAgentAvailability(defaultMode);
  const shownContext: ShownContext = {
    hasCodex: availability.codex,
    hasGemini: availability.geminiInstalled,
  };
  const terms: string[] = useMemo(() => searchTerms(query), [query]);
  const isSearching: boolean = terms.length > 0;
  const hits: SettingEntry[] = searchEntries(
    settings === null ? [] : shownEntries(settings, shownContext),
    terms,
  );
  const hitIds: ReadonlySet<SettingId> = new Set(hits.map((entry: SettingEntry) => entry.id));
  // Vor dem Laden gibt es keine Zeilen, die ein Ergebnis tragen könnten.
  const isShowingHits: boolean = isSearching && settings !== null && overview !== null;

  const isLoaded: boolean = settings !== null && overview !== null;
  useEffect(() => {
    // Erst wenn die Blöcke gezeichnet sind: beim Öffnen zur Kategorie mit Punkt bzw. der zuletzt gewählten.
    if (!isLoaded || hasScrolledToStartRef.current) {
      return;
    }
    hasScrolledToStartRef.current = true;
    if (category !== 'general') {
      scrollToCategory(category, false);
    }
    // Nur einmal beim ersten Laden; spätere Wechsel der Kategorie kommen vom Scrollen selbst.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [isLoaded]);

  function toggleMenu(menu: Exclude<OpenMenu, null>): void {
    setOpenMenu(openMenu === menu ? null : menu);
  }

  function closeMenu(): void {
    setOpenMenu(null);
  }

  function changeQuery(value: string): void {
    closeMenu();
    setQuery(value);
    contentRef.current?.scrollTo({ top: 0 });
  }

  /** Springt zum Block der Kategorie; `smooth` nur bei Klick, nicht beim Öffnen. */
  function scrollToCategory(id: SettingsCategoryId, smooth: boolean): void {
    const container: HTMLDivElement | null = contentRef.current;
    const block: Element | null | undefined = container?.querySelector(`[data-category="${id}"]`);
    if (container === null || block === null || block === undefined) {
      return;
    }
    const top: number =
      block.getBoundingClientRect().top -
      container.getBoundingClientRect().top +
      container.scrollTop;
    // Während des Gleitens soll die Hervorhebung nicht über die Zwischenkategorien flackern.
    isScrollingToRef.current = true;
    window.clearTimeout(scrollLockRef.current);
    scrollLockRef.current = window.setTimeout(
      () => {
        isScrollingToRef.current = false;
      },
      smooth ? 700 : 50,
    );
    container.scrollTo({ top, behavior: smooth ? 'smooth' : 'auto' });
  }

  function selectCategory(next: SettingsCategoryId): void {
    // Die Menüs zeichnen per Portal in den body und blieben sonst über einer ausgeblendeten Zeile stehen.
    closeMenu();
    const wasSearching: boolean = isSearching;
    setQuery('');
    setCategory(next);
    setStoredCategory(next);
    if (wasSearching) {
      // Erst nach dem Neuzeichnen: die ausgeblendeten Blöcke ändern die Lage der Überschriften.
      window.requestAnimationFrame(() => {
        scrollToCategory(next, false);
      });
      return;
    }
    scrollToCategory(next, true);
  }

  /** Die oberste Kategorie, die den oberen Rand erreicht hat, ist die aktive; am Ende die letzte. */
  function followScroll(): void {
    const container: HTMLDivElement | null = contentRef.current;
    if (container === null || isSearching || isScrollingToRef.current) {
      return;
    }
    const blocks: NodeListOf<HTMLElement> =
      container.querySelectorAll<HTMLElement>('[data-category]');
    const edge: number = container.getBoundingClientRect().top + 24;
    let current: SettingsCategoryId | null = null;
    for (const block of blocks) {
      if (block.getBoundingClientRect().top <= edge) {
        current = block.dataset.category as SettingsCategoryId;
      }
    }
    const isAtEnd: boolean =
      container.scrollTop + container.clientHeight >= container.scrollHeight - 2;
    if (isAtEnd && blocks.length > 0 && container.scrollTop > 0) {
      current = blocks[blocks.length - 1]?.dataset.category as SettingsCategoryId;
    }
    if (current !== null && current !== category) {
      setCategory(current);
      setStoredCategory(current);
    }
  }

  function reveal(path: string): void {
    setRevealError(null);
    revealItemInDir(path).catch((reason: unknown) => {
      console.error('Explorer nicht geöffnet', reason);
      setRevealError(`Explorer nicht geöffnet: ${commandErrorText(reason)}`);
    });
  }

  function saveDefaultMode(mode: Mode, effort: Effort): void {
    save({ kind: 'defaultMode', mode, effort }).catch(() => undefined);
  }

  function renderRevealButton(path: string): ReactElement {
    return (
      <button
        type="button"
        className="settings-view__button"
        onClick={(): void => {
          reveal(path);
        }}
      >
        Im Explorer zeigen
      </button>
    );
  }

  function renderErrors(): ReactElement | null {
    const sentences: string[] = [];
    if (loadError !== null) {
      sentences.push(`Einstellungen nicht ladbar: ${loadError}`);
    }
    if (saveError !== null) {
      sentences.push(`Nicht gespeichert: ${saveError}`);
    }
    if (revealError !== null) {
      sentences.push(revealError);
    }
    if (sentences.length === 0) {
      return null;
    }
    return (
      <div className="settings-view__errors" role="alert">
        {sentences.map((sentence: string) => (
          <p key={sentence} className="settings-view__error">
            {sentence}
          </p>
        ))}
        {loadError !== null && (
          <button type="button" className="settings-view__button" onClick={onReload}>
            Erneut laden
          </button>
        )}
      </div>
    );
  }

  /** Das Bedienelement einer Zeile; Name und ⓘ-Text stehen im Katalog. */
  function renderRow(id: SettingId, current: Settings, loaded: SettingsOverview): ReactElement {
    const currentMode = modeOption(current.defaultMode);
    const hasTranslator: boolean = isTranslatorMode(current.defaultOperatingMode);
    const modelList: readonly AgentModel[] = agentModels.models?.models ?? NO_AGENT_MODELS;
    const defaultAgentModel: AgentModel | null = selectedAgentModel(
      modelList,
      current.defaultAgentModel,
    );
    switch (id) {
      case 'claudeAccount':
        return <AccountRow />;
      case 'codexAccount':
        return <CodexAccountRow />;
      case 'geminiAccount':
        return <GeminiAccountRow isInstalled={availability.geminiInstalled} />;
      case 'colorScheme':
        return (
          <SettingRow id={id}>
            <ColorSchemeSegment
              value={current.colorScheme}
              onChange={(scheme): void => {
                save({ kind: 'colorScheme', value: scheme }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'terminalPlacement':
        return (
          <SettingRow id={id}>
            <TerminalPlacementSegment
              value={current.terminalPlacement}
              onChange={(placement): void => {
                save({ kind: 'terminalPlacement', value: placement }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'notePlacement':
        return (
          <SettingRow id={id}>
            <NotePlacementSegment
              value={current.notePlacement}
              onChange={(placement): void => {
                save({ kind: 'notePlacement', value: placement }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'modelProviders':
        return <ModelProvidersRow />;
      case 'cloudLimits':
        return <CloudLimitsRow />;
      case 'defaultModel':
        return (
          <DefaultModelRow
            settings={current}
            agentModels={modelList}
            isOpen={openMenu === 'model'}
            onToggle={(): void => {
              toggleMenu('model');
            }}
            onClose={closeMenu}
            save={save}
          />
        );
      case 'defaultMode':
        return (
          <SettingRow id={id}>
            <SelectButton
              label="Standard-Modus"
              value={`${currentMode.label} · Denkaufwand ${effortLabel(current.defaultEffort)}`}
              isOpen={openMenu === 'mode'}
              onToggle={(): void => {
                toggleMenu('mode');
              }}
            >
              <ModeMenu
                mode={current.defaultMode}
                effort={current.defaultEffort}
                onModeChange={(mode: Mode): void => {
                  saveDefaultMode(mode, current.defaultEffort);
                }}
                onEffortChange={(effort: Effort): void => {
                  saveDefaultMode(current.defaultMode, effort);
                }}
                onClose={closeMenu}
                placement="below"
                align="start"
                efforts={hasTranslator ? agentModelEfforts(defaultAgentModel) : undefined}
              />
            </SelectButton>
          </SettingRow>
        );
      case 'markUnsourced':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.markUnsourced}
              label="markieren"
              onChange={(checked: boolean): void => {
                save({ kind: 'markUnsourced', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'autoCompactStations':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.autoCompactStations}
              label="automatisch zusammenfassen"
              onChange={(checked: boolean): void => {
                save({ kind: 'autoCompactStations', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'autoContinueAtLimit':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.autoContinueAtLimit}
              label="automatisch weiter"
              onChange={(checked: boolean): void => {
                save({ kind: 'autoContinueAtLimit', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'maxRunningStations':
        return (
          <SettingRow id={id}>
            <Slider
              value={current.maxRunningStations}
              min={0}
              max={8}
              step={1}
              label="Obergrenze"
              format={maxRunningText}
              onCommit={(value: number): void => {
                save({ kind: 'maxRunningStations', value }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'reportEnabled':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.reportEnabled}
              label="Review-Bericht führen"
              onChange={(checked: boolean): void => {
                save({ kind: 'reportEnabled', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'autoCompactThreshold':
        return (
          <SettingRow id={id}>
            <Slider
              value={current.autoCompactThreshold}
              min={150000}
              max={500000}
              step={10000}
              label="Schwelle"
              format={(value: number): string => `${String(Math.round(value / 1000))}k Tokens`}
              onCommit={(value: number): void => {
                save({ kind: 'autoCompactThreshold', value }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'cliVersion':
        return <CliVersionRow />;
      case 'codexVersion':
        return <CodexVersionRow />;
      case 'geminiVersion':
        return <GeminiVersionRow />;
      case 'libraryDir':
        return (
          <LibraryDirRow
            libraryDir={current.libraryDir}
            onSave={(value: string | null): Promise<boolean> => save({ kind: 'libraryDir', value })}
          />
        );
      case 'libraryMirror':
        return (
          <LibraryMirrorRow
            userSkillsDir={loaded.userSkillsDir}
            userSkillCount={loaded.userSkillCount}
          />
        );
      case 'vaultEnabled':
        return (
          <LibrarySearchRow
            isEnabled={current.vaultEnabled}
            onToggle={(checked: boolean): void => {
              save({ kind: 'vaultEnabled', value: checked }).catch(() => undefined);
            }}
          />
        );
      case 'skinFigures':
      case 'skinAnimations':
      case 'skinCelebrations':
      case 'skinEasterEggs':
      case 'skinStyle':
      case 'skinPacks':
      case 'skinAgentTools':
      case 'skinToolNames':
        return (
          <SkinSettingRow
            id={id}
            settings={current}
            packs={skinPacks.packs}
            packsError={skinPacks.error}
            save={save}
          />
        );
      case 'appVersion':
        return <AppVersionRow runningSessions={runningSessionCount(sessions)} />;
      case 'workspaces':
        return (
          <SettingRow id={id}>
            <span className="settings-view__path-text">
              <span className="settings-view__path" title={loaded.workspacesDir}>
                {loaded.workspacesDir}
              </span>
            </span>
            {renderRevealButton(loaded.workspacesDir)}
          </SettingRow>
        );
      case 'diagnosticsLog':
        return (
          <SettingRow id={id}>
            <span className="settings-view__path-text">
              <span className="settings-view__path" title={loaded.logsDir}>
                {loaded.logsDir}
              </span>
            </span>
            {renderRevealButton(loaded.logsDir)}
          </SettingRow>
        );
      case 'fileAccess':
        return (
          <SettingRow id={id}>
            <span className="settings-view__plain">Workspace und Repositories des Vorhabens</span>
          </SettingRow>
        );
      case 'archiveTrim':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.archiveTrim}
              label="Bau-Ordner und große Dateien löschen"
              onChange={(checked: boolean): void => {
                save({ kind: 'archiveTrim', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'archivePurge':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.archivePurge}
              label="nach Ablauf der Frist löschen"
              onChange={(checked: boolean): void => {
                save({ kind: 'archivePurge', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'archivePurgeDays':
        return (
          <SettingRow id={id}>
            <div className="settings-view__with-note">
              <Slider
                value={current.archivePurgeDays}
                min={7}
                max={365}
                step={1}
                label="Frist"
                format={(value: number): string => `${String(value)} Tage`}
                onCommit={(value: number): void => {
                  save({ kind: 'archivePurgeDays', value }).catch(() => undefined);
                }}
              />
              <RetentionPreviewLine days={current.archivePurgeDays} />
            </div>
          </SettingRow>
        );
      case 'memoryDisplay':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.memoryDisplay}
              label={
                current.memoryDisplay
                  ? 'An: Speicher-Kachel neben dem Kontingent'
                  : 'Aus: keine Anzeige in der Seitenleiste'
              }
              onChange={(checked: boolean): void => {
                save({ kind: 'memoryDisplay', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'sessionOverview':
        return (
          <SettingRow id={id}>
            <Switch
              checked={current.sessionOverview}
              label={current.sessionOverview ? SETTING_ON_TEXT : SETTING_OFF_TEXT}
              onChange={(checked: boolean): void => {
                save({ kind: 'sessionOverview', value: checked }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      case 'idleRetire':
        return <IdleRetireRow id={id} />;
      case 'autoStartBrake':
        return (
          <SettingRow id={id}>
            <AutoStartBrakeSegment
              value={current.autoStartBrake}
              onChange={(brake): void => {
                save({ kind: 'autoStartBrake', value: brake }).catch(() => undefined);
              }}
            />
          </SettingRow>
        );
      default:
        return assertNever(id);
    }
  }

  function renderSections(
    current: Settings,
    loaded: SettingsOverview,
    hitIds: ReadonlySet<SettingId>,
  ): ReactElement[] {
    const groups: SettingGroup[] = groupEntries(shownEntries(current, shownContext));
    // Eine lange Liste: je Kategorie ein Block mit Überschrift, darin ihre Abschnitte. Alles bleibt
    // eingehängt (Konto, Version und Claude-Version fragen beim Einhängen Programme und das Netz
    // ab); bei einer Suche sind nur Blöcke, Abschnitte und Zeilen ohne Treffer ausgeblendet.
    return SETTINGS_CATEGORIES.map((meta: SettingsCategory) => {
      const categoryGroups: SettingGroup[] = groups.filter(
        (group: SettingGroup) => group.category === meta.id,
      );
      const hasCategoryHit: boolean = categoryGroups.some((group: SettingGroup) =>
        group.entries.some((entry: SettingEntry) => hitIds.has(entry.id)),
      );
      return (
        <section
          key={meta.id}
          className="settings-view__category"
          data-category={meta.id}
          aria-labelledby={`settings-category-${meta.id}`}
          hidden={isSearching && !hasCategoryHit}
        >
          <h2 id={`settings-category-${meta.id}`} className="settings-view__category-title">
            {meta.label}
          </h2>
          {meta.id === 'skins' && editingPackId !== null && !isSearching && (
            <SkinPackEditor key={editingPackId} packId={editingPackId} />
          )}
          {categoryGroups.map((group: SettingGroup) => {
            const isEditorShown: boolean =
              meta.id === 'skins' && editingPackId !== null && !isSearching;
            const hasHit: boolean = group.entries.some((entry: SettingEntry) =>
              hitIds.has(entry.id),
            );
            return (
              <section
                key={group.section}
                className="settings-view__section"
                hidden={(isSearching && !hasHit) || isEditorShown}
              >
                <h3 className="settings-view__section-title">{group.section}</h3>
                {group.entries.map((entry: SettingEntry) => (
                  <div key={entry.id} hidden={isSearching && !hitIds.has(entry.id)}>
                    {renderRow(entry.id, current, loaded)}
                  </div>
                ))}
              </section>
            );
          })}
        </section>
      );
    });
  }

  function renderSearchSummary(hitCount: number): ReactElement {
    const text: string = query.trim();
    if (hitCount === 0) {
      return <p className="settings-view__empty">{`Nichts gefunden für „${text}“.`}</p>;
    }
    return <p className="settings-view__count">{`${String(hitCount)} Treffer für „${text}“`}</p>;
  }

  function renderBody(): ReactElement | null {
    if (settings === null || overview === null) {
      if (loadError !== null) {
        return null;
      }
      return <p className="settings-view__loading">Lädt …</p>;
    }
    return (
      <>
        {isSearching && renderSearchSummary(hits.length)}
        {renderSections(settings, overview, hitIds)}
      </>
    );
  }

  return (
    <div className="settings-view">
      <header className="settings-view__header">
        <h1 className="settings-view__title">Einstellungen</h1>
        <SettingsSearchField value={query} onChange={changeQuery} />
      </header>
      <div className="settings-view__split">
        <SettingsNav
          active={isShowingHits ? null : category}
          attention={attention}
          counts={isShowingHits ? countByCategory(hits) : null}
          onSelect={selectCategory}
        />
        <div ref={contentRef} className="settings-view__scroll" onScroll={followScroll}>
          <SettingsSearchContext.Provider value={terms}>
            <div className="settings-view__content">
              {renderErrors()}
              {renderBody()}
            </div>
          </SettingsSearchContext.Provider>
        </div>
      </div>
    </div>
  );
}

/** 0 heißt unbegrenzt (ADR 100). */
function maxRunningText(value: number): string {
  if (value === 0) {
    return 'unbegrenzt';
  }
  return `höchstens ${String(value)}`;
}

function assertNever(value: never): never {
  throw new Error(`Zeile ohne Zweig in renderRow: ${String(value)}`);
}
