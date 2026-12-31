//! Erzeugt die TypeScript-Typen in src/lib/bindings/. Aufruf: `pnpm bindings` (`cargo run --example gen-bindings`).
use ts_rs::{Config, TS};
use verwalter_lib::{
    account::model::{AccountInfo, AccountStatus},
    agents::availability::AgentAvailability,
    agents::claude::models::ClaudeModel,
    agents::event::{
        Attachment, AttachmentKind, ChatEntry, Effort, Mode, ModelId, Question, QuestionAnswer,
        QuestionKind, QuestionOption, TodoItem, TodoState, ToolDetail, ToolState,
    },
    agents::models::{AgentModel, AgentModels},
    app_update::model::{
        AppUpdateProgress, AppUpdateStatus, InstallKind, InstallPhase, ReleaseInfo,
    },
    archive::model::{ArchivePage, ArchiveSnippet, ArchivedProject, ProjectRestored},
    artifacts::model::{Artifact, ArtifactKind, ArtifactList, ArtifactShowEvent},
    background::model::{
        BackgroundChangedEvent, BackgroundItem, BackgroundKind, BackgroundState, ScratchpadEntry,
        ScratchpadListing, SessionBackground, SubagentStep, TextPreview,
    },
    changes::model::{
        ChangeKind, ChangeScope, ChangesChangedEvent, ChangesReach, DiffLine, DiffLineKind,
        FileChange, FileDiff, FileLines, LineStat, RepositoryChanges, SessionChanges,
    },
    cli_update::model::{CliUpdateOutcome, CliVersionStatus},
    codex_update::model::CodexVersionStatus,
    commands::app::AppInfo,
    consumption::model::{
        BackfillState, CompareFilter, CompareView, ConsumptionReceipt, ImplementationConsumption,
        StationConsumption,
    },
    consumption::overview::{
        EndedSession, ForecastKind, QuotaForecast, SessionCost, SessionOverview,
    },
    context::model::{
        ContextBreakdown, ContextCategory, ContextChangedEvent, ContextFile, SessionContext,
    },
    db::design_candidates::{CandidateKind, CandidateStatus},
    design::candidates::{DesignCandidate, Operation, OperationCheck, OperationKind},
    environment::model::{
        BrokenLink, EnvironmentStatus, LinkCheck, MirrorDiff, MirrorKind, MirrorRun, MirrorState,
    },
    error::CommandError,
    file_links::FileLinkTarget,
    files::model::{
        DirEntry, FileContent, HistoryCommit, HistoryFile, HistorySession, IgnoredEntry,
        ProjectHistory, RepoTree, TreeFile,
    },
    gemini_update::model::GeminiVersionStatus,
    git::model::{
        GitBranch, GitBusySession, GitEntryStatus, GitForeignFile, GitLog, GitLogCommit,
        GitOpenTarget, GitOperation, GitOwnCommit, GitSessionStatus, GitSwitchMode,
    },
    implementation::model::{
        ChangeSummary, ChangeView, ImplementationChangedEvent, ImplementationRemovedEvent,
        ImplementationView, InquiryCreated, OpenQuestion, PhaseInput, PhaseMark, PhaseView,
        StationDetail, StationInput, StationState, StationTier, StationView,
    },
    lmstudio::model::{LocalModel, LocalModelKind, LocalModels},
    mcp::model::{
        McpAction, McpActionError, McpAuthWait, McpChangedEvent, McpConfigEntry, McpConfigView,
        McpDraft, McpEntryAuth, McpLoginState, McpLogout, McpOauthSettings, McpPair, McpPairDraft,
        McpProbeResult, McpServer, McpServerStatus, McpSource, McpSourceKind, McpToolInfo,
        McpTransport, SessionMcp,
    },
    memory::model::{
        MemoryDetails, MemoryLevel, MemoryOrphan, MemoryProcessTree, MemoryProgram,
        MemorySessionUsage, MemorySnapshot,
    },
    notes::model::{NoteSaved, NoteText},
    notices::model::{Denial, Notice},
    projects::model::{ProjectCreated, ProjectSummary},
    prompt_cache::model::PromptCache,
    providers::{ModelProviders, ProviderCatalog, ProviderError, ProviderVerification},
    recovery::{RecoveryKind, RecoveryNotice},
    report::model::{ReportChangedEvent, ReportView},
    repositories::model::{KnownRepository, RepositoryKind},
    retention::model::RetentionPreview,
    retro::model::{RetroExport, RetroProgress},
    review::model::{CommentTarget, ReviewComment},
    runs::model::{ProgressUnit, RunProgress, RunStatus},
    session_files::model::{
        FileRef, SessionFile, SessionFileGroup, SessionFileOrigin, SessionFilesListing,
    },
    sessions::model::{
        AwaitedScript, ChatEntryEvent, ChatPage, CloudChoice, HandoffStartedEvent, SessionOverlap,
        SessionStatus, SessionSummary,
    },
    settings::model::{
        AutoStartBrake, ColorScheme, NotePlacement, OperatingMode, PanelId, PanelWidths, Settings,
        SettingsChange, SettingsOverview, TerminalPlacement,
    },
    side::model::{SideChangedEvent, SideQuestion, SideState, SideUsage},
    skills::model::{SkillInfo, SkillKind, SkillOrigin, SkillRef, SkillUse},
    skins::model::{
        BuiltinSlot, BuiltinSlotLook, CustomSlot, FiguresData, ImageSource, ImageTarget, Motion,
        SkinData, SkinKind, SkinPack, SkinPackSummary, SlotLook, StyleColors, StyleData, ToolUsage,
    },
    terminal::model::{TerminalChanged, TerminalInfo, TerminalOutput},
    tldr::model::{
        HandoffBrief, ProjectSessionTldr, ProjectTldr, ProjectTldrView, SessionTldr,
        SessionTldrView, TldrChangedEvent,
    },
    usage::model::{
        UsageAlert, UsageBreakdown, UsageLimit, UsageOverview, UsageProvider, UsageShare,
        UsageSnapshot, UsageStatus,
    },
    vault::library::VaultLayout,
    vault::model::{
        LineEnding, MirrorCopy, VaultDeleted, VaultMirror, VaultRestoreOutcome, VaultState,
        VaultStatus, VaultText, VaultTree, VaultTreeArtifact, VaultTreeFile, VaultWrite,
        VaultWriteOutcome,
    },
    vault::search::{VaultHit, VaultQuery, VaultSearchResult},
    voice::model::{VoiceLevelEvent, VoiceModelEvent, VoiceModelState, VoicePartialEvent},
};

fn main() -> Result<(), ts_rs::ExportError> {
    let cfg =
        Config::new().with_out_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings"));
    AppInfo::export_all(&cfg)?;
    CommandError::export_all(&cfg)?;
    TreeFile::export_all(&cfg)?;
    IgnoredEntry::export_all(&cfg)?;
    RepoTree::export_all(&cfg)?;
    DirEntry::export_all(&cfg)?;
    FileContent::export_all(&cfg)?;
    FileLinkTarget::export_all(&cfg)?;
    SessionFileOrigin::export_all(&cfg)?;
    SessionFile::export_all(&cfg)?;
    SessionFileGroup::export_all(&cfg)?;
    SessionFilesListing::export_all(&cfg)?;
    FileRef::export_all(&cfg)?;
    HistoryFile::export_all(&cfg)?;
    HistoryCommit::export_all(&cfg)?;
    HistorySession::export_all(&cfg)?;
    ProjectHistory::export_all(&cfg)?;
    ModelId::export_all(&cfg)?;
    Effort::export_all(&cfg)?;
    Mode::export_all(&cfg)?;
    ToolState::export_all(&cfg)?;
    TodoState::export_all(&cfg)?;
    TodoItem::export_all(&cfg)?;
    QuestionOption::export_all(&cfg)?;
    Question::export_all(&cfg)?;
    QuestionKind::export_all(&cfg)?;
    AttachmentKind::export_all(&cfg)?;
    Attachment::export_all(&cfg)?;
    CommentTarget::export_all(&cfg)?;
    ReviewComment::export_all(&cfg)?;
    SkillOrigin::export_all(&cfg)?;
    SkillKind::export_all(&cfg)?;
    SkillInfo::export_all(&cfg)?;
    SkillRef::export_all(&cfg)?;
    SkillUse::export_all(&cfg)?;
    Denial::export_all(&cfg)?;
    Notice::export_all(&cfg)?;
    ChatEntry::export_all(&cfg)?;
    ToolDetail::export_all(&cfg)?;
    QuestionAnswer::export_all(&cfg)?;
    SessionStatus::export_all(&cfg)?;
    ProgressUnit::export_all(&cfg)?;
    RunProgress::export_all(&cfg)?;
    RunStatus::export_all(&cfg)?;
    AwaitedScript::export_all(&cfg)?;
    PromptCache::export_all(&cfg)?;
    ReportView::export_all(&cfg)?;
    ReportChangedEvent::export_all(&cfg)?;
    SessionSummary::export_all(&cfg)?;
    CloudChoice::export_all(&cfg)?;
    SessionOverlap::export_all(&cfg)?;
    ChatPage::export_all(&cfg)?;
    ChatEntryEvent::export_all(&cfg)?;
    HandoffStartedEvent::export_all(&cfg)?;
    ProjectSummary::export_all(&cfg)?;
    ProjectCreated::export_all(&cfg)?;
    ArchiveSnippet::export_all(&cfg)?;
    ArchivedProject::export_all(&cfg)?;
    ArchivePage::export_all(&cfg)?;
    ProjectRestored::export_all(&cfg)?;
    RepositoryKind::export_all(&cfg)?;
    KnownRepository::export_all(&cfg)?;
    ChangeKind::export_all(&cfg)?;
    ChangeScope::export_all(&cfg)?;
    ChangesReach::export_all(&cfg)?;
    LineStat::export_all(&cfg)?;
    FileChange::export_all(&cfg)?;
    RepositoryChanges::export_all(&cfg)?;
    SessionChanges::export_all(&cfg)?;
    ChangesChangedEvent::export_all(&cfg)?;
    DiffLineKind::export_all(&cfg)?;
    DiffLine::export_all(&cfg)?;
    FileDiff::export_all(&cfg)?;
    FileLines::export_all(&cfg)?;
    BackgroundKind::export_all(&cfg)?;
    BackgroundState::export_all(&cfg)?;
    SubagentStep::export_all(&cfg)?;
    BackgroundItem::export_all(&cfg)?;
    SessionBackground::export_all(&cfg)?;
    TextPreview::export_all(&cfg)?;
    ScratchpadEntry::export_all(&cfg)?;
    ScratchpadListing::export_all(&cfg)?;
    BackgroundChangedEvent::export_all(&cfg)?;
    ContextCategory::export_all(&cfg)?;
    ContextFile::export_all(&cfg)?;
    ContextBreakdown::export_all(&cfg)?;
    SessionContext::export_all(&cfg)?;
    ContextChangedEvent::export_all(&cfg)?;
    McpServerStatus::export_all(&cfg)?;
    McpServer::export_all(&cfg)?;
    McpAction::export_all(&cfg)?;
    McpActionError::export_all(&cfg)?;
    McpAuthWait::export_all(&cfg)?;
    SessionMcp::export_all(&cfg)?;
    McpChangedEvent::export_all(&cfg)?;
    McpSourceKind::export_all(&cfg)?;
    McpSource::export_all(&cfg)?;
    McpTransport::export_all(&cfg)?;
    McpEntryAuth::export_all(&cfg)?;
    McpLoginState::export_all(&cfg)?;
    McpLogout::export_all(&cfg)?;
    McpOauthSettings::export_all(&cfg)?;
    McpConfigEntry::export_all(&cfg)?;
    McpPair::export_all(&cfg)?;
    McpConfigView::export_all(&cfg)?;
    McpDraft::export_all(&cfg)?;
    McpPairDraft::export_all(&cfg)?;
    McpToolInfo::export_all(&cfg)?;
    McpProbeResult::export_all(&cfg)?;
    UsageAlert::export_all(&cfg)?;
    UsageLimit::export_all(&cfg)?;
    UsageShare::export_all(&cfg)?;
    UsageBreakdown::export_all(&cfg)?;
    UsageSnapshot::export_all(&cfg)?;
    UsageStatus::export_all(&cfg)?;
    UsageProvider::export_all(&cfg)?;
    UsageOverview::export_all(&cfg)?;
    AgentAvailability::export_all(&cfg)?;
    AccountInfo::export_all(&cfg)?;
    AccountStatus::export_all(&cfg)?;
    CliUpdateOutcome::export_all(&cfg)?;
    CliVersionStatus::export_all(&cfg)?;
    CodexVersionStatus::export_all(&cfg)?;
    GeminiVersionStatus::export_all(&cfg)?;
    InstallKind::export_all(&cfg)?;
    ReleaseInfo::export_all(&cfg)?;
    AppUpdateStatus::export_all(&cfg)?;
    InstallPhase::export_all(&cfg)?;
    AppUpdateProgress::export_all(&cfg)?;
    SessionTldr::export_all(&cfg)?;
    ProjectTldr::export_all(&cfg)?;
    SessionTldrView::export_all(&cfg)?;
    ProjectSessionTldr::export_all(&cfg)?;
    ProjectTldrView::export_all(&cfg)?;
    TldrChangedEvent::export_all(&cfg)?;
    HandoffBrief::export_all(&cfg)?;
    SideState::export_all(&cfg)?;
    SideUsage::export_all(&cfg)?;
    SideQuestion::export_all(&cfg)?;
    SideChangedEvent::export_all(&cfg)?;
    ColorScheme::export_all(&cfg)?;
    OperatingMode::export_all(&cfg)?;
    TerminalPlacement::export_all(&cfg)?;
    NotePlacement::export_all(&cfg)?;
    AutoStartBrake::export_all(&cfg)?;
    PanelId::export_all(&cfg)?;
    PanelWidths::export_all(&cfg)?;
    LocalModelKind::export_all(&cfg)?;
    LocalModel::export_all(&cfg)?;
    LocalModels::export_all(&cfg)?;
    ClaudeModel::export_all(&cfg)?;
    AgentModel::export_all(&cfg)?;
    AgentModels::export_all(&cfg)?;
    SkinKind::export_all(&cfg)?;
    BuiltinSlot::export_all(&cfg)?;
    Motion::export_all(&cfg)?;
    SlotLook::export_all(&cfg)?;
    BuiltinSlotLook::export_all(&cfg)?;
    CustomSlot::export_all(&cfg)?;
    FiguresData::export_all(&cfg)?;
    StyleColors::export_all(&cfg)?;
    StyleData::export_all(&cfg)?;
    SkinData::export_all(&cfg)?;
    SkinPack::export_all(&cfg)?;
    SkinPackSummary::export_all(&cfg)?;
    ImageTarget::export_all(&cfg)?;
    ImageSource::export_all(&cfg)?;
    ToolUsage::export_all(&cfg)?;
    Settings::export_all(&cfg)?;
    SettingsOverview::export_all(&cfg)?;
    SettingsChange::export_all(&cfg)?;
    VoiceModelState::export_all(&cfg)?;
    VoiceModelEvent::export_all(&cfg)?;
    VoiceLevelEvent::export_all(&cfg)?;
    VoicePartialEvent::export_all(&cfg)?;
    Artifact::export_all(&cfg)?;
    ArtifactKind::export_all(&cfg)?;
    ArtifactList::export_all(&cfg)?;
    ArtifactShowEvent::export_all(&cfg)?;
    GitOperation::export_all(&cfg)?;
    GitBusySession::export_all(&cfg)?;
    GitForeignFile::export_all(&cfg)?;
    GitOwnCommit::export_all(&cfg)?;
    GitEntryStatus::export_all(&cfg)?;
    GitSessionStatus::export_all(&cfg)?;
    GitBranch::export_all(&cfg)?;
    GitSwitchMode::export_all(&cfg)?;
    GitOpenTarget::export_all(&cfg)?;
    GitLogCommit::export_all(&cfg)?;
    GitLog::export_all(&cfg)?;
    RetroExport::export_all(&cfg)?;
    RetroProgress::export_all(&cfg)?;
    StationState::export_all(&cfg)?;
    PhaseMark::export_all(&cfg)?;
    OpenQuestion::export_all(&cfg)?;
    StationView::export_all(&cfg)?;
    StationTier::export_all(&cfg)?;
    PhaseView::export_all(&cfg)?;
    ChangeSummary::export_all(&cfg)?;
    ChangeView::export_all(&cfg)?;
    PhaseInput::export_all(&cfg)?;
    StationInput::export_all(&cfg)?;
    ImplementationView::export_all(&cfg)?;
    StationDetail::export_all(&cfg)?;
    ImplementationChangedEvent::export_all(&cfg)?;
    ImplementationRemovedEvent::export_all(&cfg)?;
    InquiryCreated::export_all(&cfg)?;
    TerminalInfo::export_all(&cfg)?;
    NoteText::export_all(&cfg)?;
    NoteSaved::export_all(&cfg)?;
    TerminalOutput::export_all(&cfg)?;
    TerminalChanged::export_all(&cfg)?;
    BrokenLink::export_all(&cfg)?;
    LinkCheck::export_all(&cfg)?;
    MirrorKind::export_all(&cfg)?;
    MirrorState::export_all(&cfg)?;
    MirrorDiff::export_all(&cfg)?;
    MirrorRun::export_all(&cfg)?;
    EnvironmentStatus::export_all(&cfg)?;
    VaultLayout::export_all(&cfg)?;
    CandidateKind::export_all(&cfg)?;
    CandidateStatus::export_all(&cfg)?;
    OperationKind::export_all(&cfg)?;
    Operation::export_all(&cfg)?;
    OperationCheck::export_all(&cfg)?;
    DesignCandidate::export_all(&cfg)?;
    VaultState::export_all(&cfg)?;
    VaultStatus::export_all(&cfg)?;
    VaultTreeFile::export_all(&cfg)?;
    VaultTreeArtifact::export_all(&cfg)?;
    VaultTree::export_all(&cfg)?;
    LineEnding::export_all(&cfg)?;
    VaultText::export_all(&cfg)?;
    VaultWrite::export_all(&cfg)?;
    VaultMirror::export_all(&cfg)?;
    VaultWriteOutcome::export_all(&cfg)?;
    MirrorCopy::export_all(&cfg)?;
    VaultDeleted::export_all(&cfg)?;
    VaultRestoreOutcome::export_all(&cfg)?;
    VaultQuery::export_all(&cfg)?;
    VaultHit::export_all(&cfg)?;
    VaultSearchResult::export_all(&cfg)?;
    RetentionPreview::export_all(&cfg)?;
    MemoryLevel::export_all(&cfg)?;
    MemorySnapshot::export_all(&cfg)?;
    RecoveryKind::export_all(&cfg)?;
    RecoveryNotice::export_all(&cfg)?;
    MemoryProcessTree::export_all(&cfg)?;
    MemorySessionUsage::export_all(&cfg)?;
    MemoryOrphan::export_all(&cfg)?;
    MemoryProgram::export_all(&cfg)?;
    MemoryDetails::export_all(&cfg)?;
    ConsumptionReceipt::export_all(&cfg)?;
    StationConsumption::export_all(&cfg)?;
    ImplementationConsumption::export_all(&cfg)?;
    CompareFilter::export_all(&cfg)?;
    CompareView::export_all(&cfg)?;
    BackfillState::export_all(&cfg)?;
    SessionCost::export_all(&cfg)?;
    EndedSession::export_all(&cfg)?;
    ForecastKind::export_all(&cfg)?;
    QuotaForecast::export_all(&cfg)?;
    SessionOverview::export_all(&cfg)?;
    verwalter_lib::db::cloud_costs::CloudLimits::export_all(&cfg)?;
    verwalter_lib::db::cloud_report::CloudScope::export_all(&cfg)?;
    verwalter_lib::db::cloud_report::CloudReport::export_all(&cfg)?;
    ModelProviders::export_all(&cfg)?;
    ProviderCatalog::export_all(&cfg)?;
    ProviderVerification::export_all(&cfg)?;
    ProviderError::export_all(&cfg)?;
    Ok(())
}
