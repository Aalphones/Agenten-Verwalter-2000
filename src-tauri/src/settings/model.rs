use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agents::event::{Effort, Mode, ModelId};
use crate::error::CommandError;

/// `System` folgt der Windows-Einstellung für hell oder dunkel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ColorScheme {
    Dark,
    Light,
    System,
}

/// Wo das Terminal-Dock sitzt (ADR 052): unter der Hauptfläche oder als Spalte rechts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TerminalPlacement {
    Bottom,
    Right,
}

/// Wo die Notiz des Vorhabens erscheint (ADR 074): im Terminal-Dock oder als Reiter oben.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NotePlacement {
    Dock,
    Tab,
}

/// Ab welcher Speicherzusage der Verwalter nichts mehr von selbst startet (ADR 100): `Caution` ab
/// `memory::CAUTION_PERCENT`, `Critical` ab `memory::CRITICAL_PERCENT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AutoStartBrake {
    Off,
    Caution,
    Critical,
}

/// Eine der fünf seitlichen Leisten, deren Breite die Oberfläche verschieben lässt (ADR 053).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PanelId {
    /// Seitenleiste mit den Vorhaben.
    Sidebar,
    /// Dateibaum der Changes.
    ChangesTree,
    /// Linke Spalte der Ansicht „Dateien“ (ADR 067).
    FilesTree,
    /// Liste der Artefakte.
    ArtifactsList,
    /// Hintergrund-Leiste.
    Background,
}

/// Gezogene Breite je Leiste in Pixeln; `None` = Standardbreite der Oberfläche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PanelWidths {
    pub sidebar: Option<u32>,
    pub changes_tree: Option<u32>,
    pub files_tree: Option<u32>,
    pub artifacts_list: Option<u32>,
    pub background: Option<u32>,
}

/// Woher die Modellanfragen der Agenten kommen (ADR 016). `ClaudeCodeLocal` startet dieselbe
/// Claude-Kommandozeile, schickt die Anfragen aber an LM Studio oder einen Cloud-Anbieter (ADR 107). `Standalone` („Autark“, ADR 017)
/// startet statt der Claude-Kommandozeile den eigenen Agenten des Verwalters. `Codex` (ADR 031)
/// startet den Übersetzer vor `codex app-server`, Gemini den vor `agy acp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OperatingMode {
    Claude,
    ClaudeCodeLocal,
    Standalone,
    Codex,
    Gemini,
}

/// Der Agent hinter einer Übersetzer-Betriebsart (ADR 103): Der Verwalter startet sich selbst als
/// Übersetzer, der das Zeilenprotokoll der Claude-Kommandozeile spricht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranslatorAgent {
    Codex,
    Gemini,
}

impl OperatingMode {
    /// `Some`, wenn die Sessions über einen Übersetzer laufen; nur dann gilt `agent_model`.
    pub fn translator(self) -> Option<TranslatorAgent> {
        match self {
            OperatingMode::Codex => Some(TranslatorAgent::Codex),
            OperatingMode::Gemini => Some(TranslatorAgent::Gemini),
            OperatingMode::Claude | OperatingMode::ClaudeCodeLocal | OperatingMode::Standalone => {
                None
            }
        }
    }

    /// Wie `translator`, für Stellen, die ein `agent_model` setzen: In jeder anderen Betriebsart
    /// hätte die Kennung keine Bedeutung.
    pub fn require_translator(self) -> Result<TranslatorAgent, CommandError> {
        self.translator().ok_or_else(|| {
            CommandError::Internal(
                "Diese Betriebsart läuft nicht über einen Übersetzer und kennt kein eigenes Agenten-Modell."
                    .to_owned(),
            )
        })
    }

    /// Das Modell läuft in LM Studio oder, mit einer Cloud-Wahl, bei einem Cloud-Anbieter.
    pub fn is_local(self) -> bool {
        match self {
            OperatingMode::ClaudeCodeLocal | OperatingMode::Standalone => true,
            OperatingMode::Claude | OperatingMode::Codex | OperatingMode::Gemini => false,
        }
    }

    /// Lokale Modelle kennen keine Denkaufwand-Stufen.
    pub fn has_effort(self) -> bool {
        !self.is_local()
    }

    /// Anzeigename der Betriebsart für Chat, Rückfragen und Fehlermeldungen; entspricht
    /// `ENGINE_LABELS` in `src/lib/agentChoice.ts`.
    pub fn display_name(self) -> &'static str {
        match self {
            OperatingMode::Claude => "Claude",
            OperatingMode::Codex => "Codex",
            OperatingMode::Gemini => "Gemini",
            OperatingMode::ClaudeCodeLocal => "LM Studio",
            OperatingMode::Standalone => "Autark",
        }
    }
}

/// Werte, die für die ganze App gelten. Betriebsart, Modelle, Modus und Denkaufwand gelten für die
/// erste Session eines neuen Vorhabens; danach wählt jede Session selbst (ADR 079).
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub color_scheme: ColorScheme,
    pub default_model: ModelId,
    pub default_effort: Effort,
    pub default_mode: Mode,
    /// Betriebsart für neue Vorhaben.
    pub default_operating_mode: OperatingMode,
    /// Kennung des Modells in LM Studio für neue Vorhaben, z. B. `google/gemma-4-12b-qat`; `None`,
    /// solange keins gewählt ist.
    pub default_local_model: Option<String>,
    /// Modell für neue Vorhaben, wenn `default_operating_mode` eine Übersetzer-Betriebsart ist;
    /// `None` = deren Standardmodell. In jeder anderen Betriebsart immer `None`.
    pub default_agent_model: Option<String>,
    /// Ordner der Bibliothek: Anweisungen, Skills, Befehle, Ausgabestile und Wissen (ADR 069);
    /// `None`, solange keiner gewählt ist.
    pub library_dir: Option<String>,
    /// Ob die Bibliothek eingelesen und durchsucht wird; Standard aus.
    pub vault_enabled: bool,
    /// Ob der Verlauf Angaben ohne Fundstelle unterstreicht (ADR 036); der Core ermittelt sie immer.
    pub mark_unsourced: bool,
    /// Ob Stationen einer Umsetzung ihren Verlauf selbst zusammenfassen (ADR 058).
    pub auto_compact_stations: bool,
    /// Kontextgröße in Tokens, ab der eine Station zusammenfasst (ADR 058).
    pub auto_compact_threshold: u32,
    /// Ob eine Station nach dem Kontingent-Limit selbst weitermacht und Windows dafür wach bleibt
    /// (ADR 063).
    pub auto_continue_at_limit: bool,
    /// Ab welcher Speicherzusage automatische Starts warten (ADR 100); Standard ab 85 %.
    pub auto_start_brake: AutoStartBrake,
    /// Höchstens so viele Stationen arbeiten zugleich, über alle Umsetzungen (ADR 100); 0 =
    /// unbegrenzt.
    pub max_running_stations: u32,
    /// Ob der Review-Bericht geführt wird: `report_*`-Werkzeuge, Anweisung an die Stationen,
    /// Ordnung am Phasenende und Reiter „Review“ (ADR 073); Standard an.
    pub report_enabled: bool,
    /// Ob die Seitenleiste die Speicher-Kachel zeigt und die Warnleiste erscheint; Standard aus.
    /// Die kürzere Ruhefrist ab Gelb wirkt unabhängig davon.
    pub memory_display: bool,
    /// Ob die Seitenleiste die Session-Kachel zeigt; Standard aus.
    pub session_overview: bool,
    /// Ob beim Archivieren Bau-Ordner und schwere Binärdateien im Scratchpad gelöscht werden
    /// (ADR 078); Standard aus.
    pub archive_trim: bool,
    /// Ob archivierte Vorhaben nach Ablauf der Frist vollständig gelöscht werden (ADR 078);
    /// Standard aus.
    pub archive_purge: bool,
    /// Frist in Tagen ab dem Archivieren, nach der ein Vorhaben gelöscht wird (ADR 078).
    pub archive_purge_days: u32,
    pub terminal_placement: TerminalPlacement,
    /// Wo die Notiz des Vorhabens erscheint (ADR 074).
    pub note_placement: NotePlacement,
    /// Gezogene Höhe des Terminal-Docks in Pixeln.
    pub terminal_height: u32,
    /// Gezogene Breite des Terminal-Docks in Pixeln.
    pub terminal_width: u32,
    /// Breite je Leiste in Pixeln; `None` = Standardbreite der Oberfläche (ADR 053).
    pub panel_widths: PanelWidths,
    /// ID des aktiven Figurenpakets (ADR 065); `None` = keine Figur.
    pub skin_figures: Option<String>,
    /// ID des aktiven Stilpakets; `None` = Standardfarben ohne Hintergrundbilder.
    pub skin_style: Option<String>,
    /// Ob Figuren sich bewegen; `None` = die Windows-Einstellung „Animationen“ entscheidet
    /// (`prefers-reduced-motion`).
    pub skin_animations: Option<bool>,
    /// Ob ein Feier-Moment erscheint, wenn eine Antwort etwas Besonderes enthält.
    pub skin_celebrations: bool,
    /// Ob versteckte Überraschungen aktiv sind.
    pub skin_easter_eggs: bool,
    /// Ob ein neu gestarteter Agent die `skin_*`-Werkzeuge bekommt.
    pub skin_agent_tools: bool,
}

/// Was die Einstellungsseite zeigt: die Werte und die Ordner, die sie nur anzeigt.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SettingsOverview {
    pub settings: Settings,
    /// Absolut: `<Benutzerordner>\.claude\skills`.
    pub user_skills_dir: String,
    /// Skills des Benutzers ohne Befehle.
    pub user_skill_count: u32,
    /// Absolut: `<Benutzerordner>\.verwalter\workspaces`.
    pub workspaces_dir: String,
    /// Absolut: `<Benutzerordner>\.verwalter\logs`.
    pub logs_dir: String,
}

/// Eine Änderung aus der Einstellungsseite. Modus und Denkaufwand ändern sich gemeinsam, weil sie
/// im selben Menü stehen.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SettingsChange {
    ColorScheme {
        value: ColorScheme,
    },
    DefaultModel {
        value: ModelId,
    },
    DefaultMode {
        mode: Mode,
        effort: Effort,
    },
    /// Für Claude und die lokalen Betriebsarten; verwirft das Modell der Übersetzer-Betriebsart.
    DefaultOperatingMode {
        value: OperatingMode,
    },
    DefaultLocalModel {
        value: String,
    },
    /// Eine Übersetzer-Betriebsart samt ihrem Modell; `None` wählt deren Standardmodell. Beide
    /// Werte gehören zusammen, weil eine Kennung nur in ihrer Betriebsart gilt (ADR 103).
    DefaultAgent {
        operating_mode: OperatingMode,
        agent_model: Option<String>,
    },
    /// `None` oder ein leerer Text entfernt den Ordner der Bibliothek.
    LibraryDir {
        value: Option<String>,
    },
    VaultEnabled {
        value: bool,
    },
    MarkUnsourced {
        value: bool,
    },
    AutoCompactStations {
        value: bool,
    },
    AutoCompactThreshold {
        value: u32,
    },
    AutoContinueAtLimit {
        value: bool,
    },
    AutoStartBrake {
        value: AutoStartBrake,
    },
    MaxRunningStations {
        value: u32,
    },
    ReportEnabled {
        value: bool,
    },
    MemoryDisplay {
        value: bool,
    },
    SessionOverview {
        value: bool,
    },
    ArchiveTrim {
        value: bool,
    },
    ArchivePurge {
        value: bool,
    },
    ArchivePurgeDays {
        value: u32,
    },
    TerminalPlacement {
        value: TerminalPlacement,
    },
    NotePlacement {
        value: NotePlacement,
    },
    TerminalHeight {
        value: u32,
    },
    TerminalWidth {
        value: u32,
    },
    /// `None` löscht die gemerkte Breite und stellt die Standardbreite wieder her.
    PanelWidth {
        panel: PanelId,
        value: Option<u32>,
    },
    /// `None` schaltet die Figur ab. Die ID muss ein vorhandenes Figurenpaket nennen.
    SkinFigures {
        value: Option<String>,
    },
    /// `None` stellt Farben und Hintergründe auf Standard. Die ID muss ein vorhandenes Stilpaket
    /// nennen.
    SkinStyle {
        value: Option<String>,
    },
    SkinAnimations {
        value: bool,
    },
    SkinCelebrations {
        value: bool,
    },
    SkinEasterEggs {
        value: bool,
    },
    SkinAgentTools {
        value: bool,
    },
}
