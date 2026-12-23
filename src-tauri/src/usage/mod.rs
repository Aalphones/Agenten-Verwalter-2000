//! Kontingente der Abos von Claude, Codex und Gemini: je ein Zwischenspeicher, Abruf über einen
//! Hilfsprozess (ADR 079, ADR 103).
pub mod model;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager};

use crate::agents::claude::helper;
use crate::agents::claude::locate::find_claude;
use crate::agents::claude::protocol::get_usage;
use crate::agents::claude::stats;
use crate::agents::event::RateLimitInfo;
use crate::codex::rate_limits;
use crate::filesystem::workspace::data_dir;
use crate::gemini;
use model::{UsageAlert, UsageOverview, UsageProvider, UsageSnapshot, UsageStatus};

const MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(30);
const HELPER_TIMEOUT: Duration = Duration::from_secs(20);
const STATUS_ALLOWED: &str = "allowed";
const KIND_SESSION: &str = "session";
const KIND_WEEKLY: &str = "weekly_all";
const WINDOW_FIVE_HOUR: &str = "five_hour";
const WINDOW_SEVEN_DAY: &str = "seven_day";
const PERCENT_PER_SHARE: f64 = 100.0;
pub const USAGE_CHANGED_EVENT: &str = "usage://changed";

/// Das Kontingent kommt von einem eigenen kurzlebigen `claude.exe`, nicht vom Agenten einer
/// Session: ohne laufenden Agenten gäbe es sonst gar keine Zahl, und dieselbe Zahl bräuchte zwei
/// Wege (ADR 008).
#[derive(Default)]
pub struct UsageService {
    claude: Mutex<UsageCache>,
    codex: Mutex<UsageCache>,
    gemini: Mutex<UsageCache>,
}

#[derive(Default)]
struct UsageCache {
    snapshot: Option<UsageSnapshot>,
    alert: Option<UsageAlert>,
    error: Option<String>,
    is_loading: bool,
    last_started: Option<Instant>,
}

impl UsageService {
    pub fn new() -> UsageService {
        UsageService::default()
    }

    /// Alle Stände, ohne einen Abruf zu starten. Die von Codex und Gemini gibt es nur, solange
    /// die jeweilige Betriebsart nutzbar ist.
    pub fn overview(&self, is_codex_usable: bool, is_gemini_usable: bool) -> UsageOverview {
        UsageOverview {
            claude: self.status(UsageProvider::Claude),
            codex: is_codex_usable.then(|| self.status(UsageProvider::Codex)),
            gemini: is_gemini_usable.then(|| self.status(UsageProvider::Gemini)),
        }
    }

    fn status(&self, provider: UsageProvider) -> UsageStatus {
        let cache = self.lock(provider);
        UsageStatus {
            snapshot: cache.snapshot.clone(),
            alert: cache.alert.clone(),
            error: cache.error.clone(),
            is_loading: cache.is_loading,
        }
    }

    /// Übernimmt den Stand aus dem `rate_limit_event` einer Claude-Antwort sofort, ohne
    /// Hilfsprozess: Prozentwerte eines vorhandenen Stands und die Warnung. Ohne Stand bleibt nur
    /// die Warnung.
    pub fn apply_rate_limit(&self, app: &AppHandle, session_id: &str, info: &RateLimitInfo) {
        if info.rate_limit_type.as_deref() == Some(WINDOW_FIVE_HOUR)
            && let Some(share) = info.five_hour
        {
            let sample = crate::consumption::model::QuotaSample {
                at: now_ms(),
                source: "event".to_owned(),
                five_hour: Some(share),
                seven_day: info.seven_day,
                resets_at: info.resets_at,
                limited: info.status != STATUS_ALLOWED,
                session_id: Some(session_id.to_owned()),
            };
            if let Err(error) = app
                .state::<std::sync::Arc<crate::db::Database>>()
                .with(|connection| crate::db::quota::insert_sample(connection, &sample))
            {
                eprintln!("Kontingent-Probe nicht gespeichert: {error}");
            }
        }
        {
            let mut cache = self.lock(UsageProvider::Claude);
            if let Some(snapshot) = cache.snapshot.as_mut() {
                set_percent(snapshot, KIND_SESSION, info.five_hour);
                set_percent(snapshot, KIND_WEEKLY, info.seven_day);
            }
            cache.alert = alert_of(info);
        }
        emit_changed(app);
    }

    /// Startet einen Abruf von `provider` im Hintergrund und kehrt sofort zurück. Nie zwei Abrufe
    /// desselben Abos gleichzeitig; ohne `force` höchstens einer je `MIN_REFRESH_INTERVAL`.
    pub fn refresh(&self, app: &AppHandle, provider: UsageProvider, force: bool) {
        {
            let mut cache = self.lock(provider);
            if cache.is_loading {
                return;
            }
            let is_recent = cache
                .last_started
                .is_some_and(|started: Instant| started.elapsed() < MIN_REFRESH_INTERVAL);
            if is_recent && !force {
                return;
            }
            cache.is_loading = true;
            cache.last_started = Some(Instant::now());
        }
        emit_changed(app);
        let worker_app = app.clone();
        let spawned = thread::Builder::new()
            .name("usage-refresh".to_owned())
            .spawn(move || {
                let result = fetch(&worker_app, provider);
                worker_app
                    .state::<UsageService>()
                    .finish(&worker_app, provider, result);
            });
        if let Err(error) = spawned {
            self.finish(app, provider, Err(format!("Abruf startet nicht: {error}")));
        }
    }

    fn finish(
        &self,
        app: &AppHandle,
        provider: UsageProvider,
        result: Result<UsageSnapshot, String>,
    ) {
        let sample = if provider == UsageProvider::Claude {
            result
                .as_ref()
                .ok()
                .and_then(|snapshot| {
                    snapshot
                        .limits
                        .iter()
                        .find(|limit| limit.kind == KIND_SESSION)
                })
                .and_then(|limit| Some((limit.percent, limit.resets_at.as_deref()?)))
                .and_then(|(percent, reset)| {
                    chrono::DateTime::parse_from_rfc3339(reset)
                        .ok()
                        .map(|reset| crate::consumption::model::QuotaSample {
                            at: now_ms(),
                            source: "fetch".to_owned(),
                            five_hour: Some(f64::from(percent) / 100.0),
                            seven_day: None,
                            resets_at: Some(reset.timestamp()),
                            limited: false,
                            session_id: None,
                        })
                })
        } else {
            None
        };
        {
            let mut cache = self.lock(provider);
            match result {
                Ok(snapshot) => {
                    cache.snapshot = Some(snapshot);
                    cache.error = None;
                }
                Err(error) => cache.error = Some(error),
            }
            cache.is_loading = false;
        }
        if let Some(sample) = sample
            && let Err(error) = app
                .state::<std::sync::Arc<crate::db::Database>>()
                .with(|connection| crate::db::quota::insert_sample(connection, &sample))
        {
            eprintln!("Kontingent-Probe nicht gespeichert: {error}");
        }
        emit_changed(app);
    }

    fn lock(&self, provider: UsageProvider) -> MutexGuard<'_, UsageCache> {
        let cache: &Mutex<UsageCache> = match provider {
            UsageProvider::Claude => &self.claude,
            UsageProvider::Codex => &self.codex,
            UsageProvider::Gemini => &self.gemini,
        };
        cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn fetch(app: &AppHandle, provider: UsageProvider) -> Result<UsageSnapshot, String> {
    let mut snapshot = match provider {
        UsageProvider::Claude => fetch_claude(app)?,
        UsageProvider::Codex => rate_limits::fetch()?,
        UsageProvider::Gemini => gemini::usage::fetch()?,
    };
    snapshot.fetched_at = now_ms();
    Ok(snapshot)
}

fn fetch_claude(app: &AppHandle) -> Result<UsageSnapshot, String> {
    let exe = find_claude().ok_or_else(|| "Claude-Kommandozeile nicht gefunden".to_owned())?;
    let dir = data_dir(app).map_err(|error| error.to_string())?;
    let body = helper::ask_once(&exe, &dir, get_usage(), HELPER_TIMEOUT)?;
    stats::usage_snapshot(&body).ok_or_else(|| "Antwort von Claude unlesbar".to_owned())
}

/// Ohne Anteil bleibt der Wert des Eintrags, wie er ist.
fn set_percent(snapshot: &mut UsageSnapshot, kind: &str, share: Option<f64>) {
    let Some(share) = share else {
        return;
    };
    if let Some(limit) = snapshot
        .limits
        .iter_mut()
        .find(|limit: &&mut model::UsageLimit| limit.kind == kind)
    {
        limit.percent = stats::clamped_percent(share * PERCENT_PER_SHARE);
    }
}

fn alert_of(info: &RateLimitInfo) -> Option<UsageAlert> {
    if info.status == STATUS_ALLOWED {
        return None;
    }
    let share = match info.rate_limit_type.as_deref() {
        Some(WINDOW_FIVE_HOUR) => info.five_hour,
        Some(WINDOW_SEVEN_DAY) => info.seven_day,
        _ => None,
    };
    Some(UsageAlert {
        status: info.status.clone(),
        limit_kind: info.rate_limit_type.clone(),
        percent: share.map(|value: f64| stats::clamped_percent(value * PERCENT_PER_SHARE)),
        resets_at: info
            .resets_at
            .and_then(|seconds: i64| u64::try_from(seconds).ok())
            .map(rate_limits::iso_utc),
    })
}

/// Meldet, dass sich die Übersicht geändert hat; die Oberfläche lädt sie dann neu.
pub(crate) fn emit_changed(app: &AppHandle) {
    if let Err(error) = app.emit(USAGE_CHANGED_EVENT, ()) {
        eprintln!("Kontingent-Ereignis nicht gesendet: {error}");
    }
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |elapsed: Duration| elapsed.as_secs_f64() * 1000.0)
}
