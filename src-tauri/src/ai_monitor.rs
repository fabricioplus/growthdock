use crate::config::{self, AiSubscription, UsageWindow};
use crate::logger;
use chrono::{DateTime, Duration, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

const CLAUDE_BRIDGE_SCRIPT_NAME: &str = "claude-status-bridge.ps1";
const CLAUDE_BRIDGE_CLI_FLAG: &str = "--claude-statusline";
const CLAUDE_RATE_LIMITS_FILE_NAME: &str = "claude-rate-limits.json";
const CLAUDE_PREV_STATUSLINE_FILE_NAME: &str = "claude-prev-statusline.json";

const GEMINI_BRIDGE_SCRIPT_NAME: &str = "gemini-usage-bridge.ps1";
const GEMINI_USAGE_LOG_FILE_NAME: &str = "gemini-usage.jsonl";
const GEMINI_HOOK_NAME: &str = "growthdock-usage-bridge";

type SnapshotCache<T> = OnceLock<Mutex<Option<(DateTime<Utc>, T)>>>;
static AGY_EXE_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
static AGY_USAGE_CACHE: SnapshotCache<AgyGeminiSnapshot> = OnceLock::new();
static AGY_USAGE_LAST_ATTEMPT: OnceLock<Mutex<Option<DateTime<Utc>>>> = OnceLock::new();
static CLAUDE_CACHE_RECOVERY: OnceLock<()> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalAiTelemetry {
    pub provider: String,
    pub detected: bool,
    pub sync_mode: String,
    pub bridge_installed: bool,
    pub cli_version: Option<String>,
    pub detected_windows: Vec<String>,
    pub data_dir: Option<String>,
    pub plan_detected: Option<String>,
    pub model_latest: Option<String>,
    pub primary_label: Option<String>,
    pub primary_used_pct: Option<f64>,
    pub primary_resets_at: Option<String>,
    pub primary_window_hours: Option<f64>,
    pub secondary_label: Option<String>,
    pub secondary_used_pct: Option<f64>,
    pub secondary_resets_at: Option<String>,
    pub secondary_window_hours: Option<f64>,
    pub sessions_last_5h: u32,
    pub sessions_last_24h: u32,
    pub sessions_last_7d: u32,
    pub messages_last_5h: u64,
    pub messages_last_24h: u64,
    pub messages_last_7d: u64,
    pub tokens_last_5h: u64,
    pub tokens_last_24h: u64,
    pub tokens_last_7d: u64,
    pub weighted_tokens_5h: f64,
    pub weighted_tokens_7d: f64,
    pub last_activity_at: Option<String>,
    pub source_summary: String,
    pub synced_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSyncResult {
    pub subscriptions: Vec<AiSubscription>,
    pub telemetry: Vec<LocalAiTelemetry>,
}

/// Evalúa todas las suscripciones y reinicia automáticamente las ventanas
/// cuyo tiempo de restablecimiento ya expiró. Devuelve `true` si hubo cambios.
pub fn process_auto_resets(subs: &mut [AiSubscription]) -> bool {
    let now = Utc::now();
    let mut changed = false;

    for sub in subs.iter_mut() {
        if !sub.enabled {
            continue;
        }
        if advance_window_if_expired(&mut sub.primary_window, now) {
            changed = true;
        }
        if let Some(ref mut sec) = sub.secondary_window {
            if advance_window_if_expired(sec, now) {
                changed = true;
            }
        }
    }

    changed
}

fn advance_window_if_expired(window: &mut UsageWindow, now: DateTime<Utc>) -> bool {
    if !window.auto_reset || window.cycle_hours <= 0.0 {
        return false;
    }

    let Ok(parsed) = DateTime::parse_from_rfc3339(&window.next_reset_at) else {
        return false;
    };
    let next_reset = parsed.with_timezone(&Utc);
    if now < next_reset {
        return false;
    }

    // Saltar ciclos vencidos en tiempo constante, manteniendo la hora original.
    let elapsed = (now - next_reset).num_seconds();
    let Some(next) = next_cycle_after(next_reset, window.cycle_hours, elapsed) else {
        return false;
    };

    window.used = 0.0;
    window.last_reset_at = Some(now.to_rfc3339());
    window.next_reset_at = next.to_rfc3339();
    true
}

pub fn next_cycle_after(start: DateTime<Utc>, hours: f64, elapsed: i64) -> Option<DateTime<Utc>> {
    if !hours.is_finite() || hours <= 0.0 {
        return None;
    }
    let seconds = (hours * 3600.0).max(60.0) as i64;
    let cycles = elapsed / seconds + 1;
    start.checked_add_signed(Duration::try_seconds(seconds.checked_mul(cycles)?)?)
}

/// Las consultas nunca instalan ni retiran integraciones en los archivos de los CLI.
pub fn scan_local_telemetry(subs: &[AiSubscription], mode: ScanMode) -> Vec<LocalAiTelemetry> {
    // Solo los trabajadores de telemetría esperan aquí. No se conserva el
    // bloqueo de la configuración mientras se consulta el disco o un CLI.
    static SCAN: Mutex<()> = Mutex::new(());
    let _scan = SCAN.lock().unwrap_or_else(|error| error.into_inner());
    let enabled = |provider: &str| {
        subs.iter()
            .any(|s| s.provider == provider && s.enabled && s.auto_track_local)
    };
    let mut results = Vec::new();
    if enabled("codex") {
        let mut tel = scan_codex_local();
        tel.bridge_installed = crate::ai_integrations::codex_active();
        results.push(tel);
    }
    if enabled("claude-code") {
        CLAUDE_CACHE_RECOVERY.get_or_init(rescue_and_cleanup_claude_tmp_files);
        results.push(scan_claude_code_local());
    }
    if enabled("gemini") {
        results.push(scan_gemini_cli());
    }
    if enabled("antigravity") {
        results.push(scan_antigravity(mode));
    }
    results
}

// Resolver únicamente .exe desde rutas absolutas. No iniciar where.exe ni
// ejecutar --version durante un muestreo de cuotas.
#[cfg(windows)]
fn find_cli_on_path(exe: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(exe))
        .find(|path| path.is_file())
}

#[cfg(windows)]
fn background_cli(exe: &Path) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows_sys::Win32::System::Threading::DETACHED_PROCESS;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    // CREATE_NO_WINDOW aún reserva una consola. Estos comandos usan canales
    // de entrada/salida, sin consola ni ventana que pueda tomar el foco.
    let mut command = Command::new(exe);
    command
        .creation_flags(DETACHED_PROCESS)
        .show_window(SW_HIDE as u16)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    command
}

#[cfg(windows)]
fn find_agy_executable() -> Option<PathBuf> {
    AGY_EXE_CACHE
        .get_or_init(|| {
            if let Some(home) = dirs::home_dir() {
                let candidates = [
                    home.join(".gemini").join("bin").join("agy.exe"),
                    home.join(".local").join("bin").join("agy.exe"),
                    home.join(".gemini")
                        .join("antigravity")
                        .join("bin")
                        .join("agy.exe"),
                ];
                for c in candidates {
                    if c.is_file() {
                        return Some(c);
                    }
                }
            }
            find_cli_on_path("agy.exe")
        })
        .clone()
}

// El temporizador y la apertura del panel solo leen archivos y caché.
// Los ejecutables de terceros pueden iniciar a su vez una consola propia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanMode {
    Local,
    Manual,
}

#[cfg(windows)]
impl ScanMode {
    fn allows_cli(self, last: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
        self == Self::Manual
            && last.is_none_or(|last| now < last || now - last >= Duration::seconds(5))
    }
}

#[cfg(windows)]
fn begin_manual_query(mode: ScanMode, attempts: &OnceLock<Mutex<Option<DateTime<Utc>>>>) -> bool {
    let Ok(mut last) = attempts.get_or_init(|| Mutex::new(None)).lock() else {
        return false;
    };
    let now = Utc::now();
    if !mode.allows_cli(*last, now) || crate::windows_tracker::is_fullscreen_app_active() {
        return false;
    }
    *last = Some(now);
    true
}

fn label_for_window_hours(hours: f64) -> String {
    if hours <= 6.5 {
        format!("Ventana {} horas", hours.round() as u32)
    } else if hours <= 30.0 {
        "Cuota Diaria (24h)".to_string()
    } else if hours <= 200.0 {
        "Cuota Semanal (7d)".to_string()
    } else {
        "Ciclo Mensual (30d)".to_string()
    }
}

fn tag_for_window_hours(hours: f64) -> String {
    if hours <= 6.5 {
        format!("{}h", hours.round() as u32)
    } else if hours <= 30.0 {
        "24h".to_string()
    } else if hours <= 200.0 {
        "7d".to_string()
    } else {
        "30d".to_string()
    }
}

fn apply_adaptive_exact_windows(
    sub: &mut AiSubscription,
    tel: &LocalAiTelemetry,
    now: DateTime<Utc>,
) -> bool {
    let mut changed = false;

    // 1) Ventana principal adaptativa (si el plan/versión solo trae 7d, ya viene promovida a primary)
    if let Some(pct) = tel.primary_used_pct {
        if let Some(ref lbl) = tel.primary_label {
            if sub.primary_window.label != *lbl {
                sub.primary_window.label = lbl.clone();
                changed = true;
            }
        }
        if let Some(hours) = tel.primary_window_hours {
            if (sub.primary_window.cycle_hours - hours).abs() > 0.01 {
                sub.primary_window.cycle_hours = hours;
                changed = true;
            }
        }
        let target = if sub.primary_window.unit == "%" {
            pct.clamp(0.0, 100.0)
        } else {
            ((pct / 100.0) * sub.primary_window.limit).clamp(0.0, sub.primary_window.limit.max(0.0))
        };
        let rounded = (target * 10.0).round() / 10.0;
        if (sub.primary_window.used - rounded).abs() > 0.05 {
            sub.primary_window.used = rounded;
            changed = true;
        }
        if let Some(ref reset_iso) = tel.primary_resets_at {
            if sub.primary_window.next_reset_at != *reset_iso {
                sub.primary_window.next_reset_at = reset_iso.clone();
                changed = true;
            }
        }
    }

    // 2) Ventana secundaria adaptativa:
    //    - Si el CLI reporta 2 ventanas (ej. 5h + 7d), crea o actualiza secondary_window.
    //    - Si el CLI/plan SOLO reporta 1 ventana (ej. Claude Opus 5.5 / Ultra sin límite de 5h),
    //      elimina la ventana fantasma para que la UI se adapte exactamente a ese plan.
    if let Some(s_pct) = tel.secondary_used_pct {
        let s_hours = tel.secondary_window_hours.unwrap_or(168.0);
        let s_label = tel
            .secondary_label
            .clone()
            .unwrap_or_else(|| label_for_window_hours(s_hours));
        let s_reset = tel
            .secondary_resets_at
            .clone()
            .or_else(|| {
                sub.secondary_window
                    .as_ref()
                    .map(|s| s.next_reset_at.clone())
            })
            .unwrap_or_else(|| {
                next_cycle_after(now, s_hours, 0)
                    .unwrap_or(now + Duration::days(7))
                    .to_rfc3339()
            });

        if let Some(ref mut sec) = sub.secondary_window {
            if sec.label != s_label {
                sec.label = s_label;
                changed = true;
            }
            if (sec.cycle_hours - s_hours).abs() > 0.01 {
                sec.cycle_hours = s_hours;
                changed = true;
            }
            let target = if sec.unit == "%" {
                s_pct.clamp(0.0, 100.0)
            } else {
                ((s_pct / 100.0) * sec.limit).clamp(0.0, sec.limit.max(0.0))
            };
            let rounded = (target * 10.0).round() / 10.0;
            if (sec.used - rounded).abs() > 0.05 {
                sec.used = rounded;
                changed = true;
            }
            if sec.next_reset_at != s_reset {
                sec.next_reset_at = s_reset;
                changed = true;
            }
        } else {
            sub.secondary_window = Some(UsageWindow {
                label: s_label,
                used: (s_pct.clamp(0.0, 100.0) * 10.0).round() / 10.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: s_hours,
                next_reset_at: s_reset,
                auto_reset: true,
                last_reset_at: None,
            });
            changed = true;
        }
    } else if tel.primary_used_pct.is_some() && sub.secondary_window.is_some() {
        sub.secondary_window = None;
        changed = true;
    }

    changed
}

pub fn apply_telemetry_to_subscriptions(
    subs: &mut [AiSubscription],
    telemetry: &[LocalAiTelemetry],
) -> bool {
    let mut changed = process_auto_resets(subs);
    let now = Utc::now();

    for sub in subs.iter_mut() {
        if !sub.enabled || !sub.auto_track_local {
            continue;
        }
        let Some(tel) = telemetry.iter().find(|t| t.provider == sub.provider) else {
            continue;
        };
        if !tel.detected {
            continue;
        }

        if sub.provider == "gemini" {
            if tel.sync_mode != "cli-hook" {
                continue;
            }
            let count = tel.messages_last_24h as f64;
            if sub.primary_window.used != count
                || sub.measurement_source != "counter"
                || sub.measured_at != tel.last_activity_at
            {
                sub.primary_window.used = count;
                sub.measurement_source = "counter".into();
                sub.measured_at.clone_from(&tel.last_activity_at);
                changed = true;
            }
            continue;
        }
        if tel.sync_mode != "exact-server"
            || !matches!(
                sub.provider.as_str(),
                "codex" | "claude-code" | "antigravity"
            )
        {
            continue;
        }
        if let (Some(new), Some(old)) =
            (tel.last_activity_at.as_deref(), sub.measured_at.as_deref())
        {
            if let (Ok(new), Ok(old)) = (
                DateTime::parse_from_rfc3339(new),
                DateTime::parse_from_rfc3339(old),
            ) {
                if new < old {
                    continue;
                }
            }
        }
        if let Some(plan) = &tel.plan_detected {
            if sub.plan_name != *plan {
                sub.plan_name.clone_from(plan);
                changed = true;
            }
        }
        let source = if sub.provider == "codex" {
            "local"
        } else {
            "official"
        };
        if sub.measurement_source != source || sub.measured_at != tel.last_activity_at {
            sub.measurement_source = source.into();
            sub.measured_at.clone_from(&tel.last_activity_at);
            changed = true;
        }
        if !sub.primary_window.auto_reset {
            sub.primary_window.auto_reset = true;
            changed = true;
        }
        if let Some(sec) = sub.secondary_window.as_mut() {
            if !sec.auto_reset {
                sec.auto_reset = true;
                changed = true;
            }
        }
        changed |= apply_adaptive_exact_windows(sub, tel, now);
    }
    changed
}

fn system_time_to_utc(st: SystemTime) -> DateTime<Utc> {
    DateTime::<Utc>::from(st)
}

fn collect_recent_files(
    root: &Path,
    max_depth: usize,
    ext_filter: Option<&str>,
    since: DateTime<Utc>,
    out: &mut Vec<(PathBuf, DateTime<Utc>)>,
) {
    if max_depth == 0 || !root.exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_ascii_lowercase();

        // Excluir explícitamente cualquier directorio o archivo de credenciales/secretos
        if file_name.contains("credential")
            || file_name.contains("secret")
            || file_name.contains("auth")
            || file_name.contains("oauth")
        {
            continue;
        }

        let Ok(meta) = entry.metadata() else {
            continue;
        };

        if meta.is_dir() {
            collect_recent_files(&path, max_depth - 1, ext_filter, since, out);
        } else if meta.is_file() {
            if let Some(ext) = ext_filter {
                let matches_ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case(ext))
                    .unwrap_or(false);
                if !matches_ext {
                    continue;
                }
            }
            if let Ok(modified) = meta.modified() {
                let mod_utc = system_time_to_utc(modified);
                if mod_utc >= since {
                    out.push((path, mod_utc));
                }
            }
        }
    }
}

fn unix_secs_to_utc(secs: i64) -> Option<DateTime<Utc>> {
    Utc.timestamp_opt(secs, 0).single()
}

fn parse_timestamp_value(val: &serde_json::Value) -> Option<DateTime<Utc>> {
    if let Some(n) = val.as_i64() {
        let secs = if n > 10_000_000_000 { n / 1000 } else { n };
        return unix_secs_to_utc(secs);
    }
    if let Some(f) = val.as_f64() {
        let n = f.round() as i64;
        let secs = if n > 10_000_000_000 { n / 1000 } else { n };
        return unix_secs_to_utc(secs);
    }
    if let Some(s) = val.as_str() {
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Some(dt.with_timezone(&Utc));
        }
        if let Ok(n) = s.trim().parse::<i64>() {
            let secs = if n > 10_000_000_000 { n / 1000 } else { n };
            return unix_secs_to_utc(secs);
        }
    }
    None
}

// ==================== PUENTE OFICIAL STATUSLINE DE CLAUDE CODE ====================
// Claude Code provee un hook oficial y documentado ("statusLine" en ~/.claude/settings.json)
// que envía en stdin el objeto exacto `rate_limits.five_hour` y `rate_limits.seven_day`
// (mismos porcentajes que `/usage`), sin tocar credenciales ni tokens OAuth.

fn claude_bridge_script_path() -> PathBuf {
    config::app_data_dir().join(CLAUDE_BRIDGE_SCRIPT_NAME)
}

fn claude_rate_limits_file() -> PathBuf {
    config::app_data_dir().join(CLAUDE_RATE_LIMITS_FILE_NAME)
}

fn claude_prev_statusline_file() -> PathBuf {
    config::app_data_dir().join(CLAUDE_PREV_STATUSLINE_FILE_NAME)
}

fn claude_settings_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".claude").join("settings.json"))
}

fn is_our_claude_statusline_cmd(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    lower.contains(CLAUDE_BRIDGE_SCRIPT_NAME) || lower.contains(CLAUDE_BRIDGE_CLI_FLAG)
}

pub fn is_claude_bridge_installed() -> bool {
    let Some(settings_path) = claude_settings_path() else {
        return false;
    };
    let Ok(raw) = fs::read_to_string(&settings_path) else {
        return false;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return false;
    };
    val.get("statusLine")
        .and_then(|sl| sl.get("command"))
        .and_then(|c| c.as_str())
        .map(is_our_claude_statusline_cmd)
        .unwrap_or(false)
}

fn bucket_used_pct(entry: &serde_json::Value) -> Option<f64> {
    entry
        .get("used_percentage")
        .or_else(|| entry.get("used_percent"))
        .and_then(|v| v.as_f64())
        .map(|v| v.clamp(0.0, 100.0))
}

fn bucket_resets_at_secs(entry: &serde_json::Value) -> Option<i64> {
    entry
        .get("resets_at")
        .and_then(parse_timestamp_value)
        .map(|dt| dt.timestamp())
}

fn has_valid_rate_limits_obj(val: Option<&serde_json::Value>) -> bool {
    let Some(obj) = val.and_then(|v| v.as_object()) else {
        return false;
    };
    obj.values().any(|entry| bucket_used_pct(entry).is_some())
}

/// Fusión monotónica por ventana (`resets_at`) para múltiples terminales abiertas de Claude Code:
/// - Dentro del MISMO ciclo (`resets_at` igual), conserva siempre el mayor % usado (una pestaña inactiva
///   con 91% jamás sobrescribe una pestaña activa que ya llegó al 100%).
/// - Cuando inicia un ciclo nuevo (`resets_at` más reciente o el anterior ya expiró), acepta el valor nuevo.
fn merge_claude_rate_limits_json(
    prev_rl: Option<&serde_json::Value>,
    incoming_rl: Option<&serde_json::Value>,
    now_secs: i64,
) -> Option<serde_json::Value> {
    let prev_obj = prev_rl.and_then(|v| v.as_object());
    let inc_obj = incoming_rl
        .and_then(|v| v.as_object())
        .filter(|o| o.values().any(|entry| bucket_used_pct(entry).is_some()));

    match (prev_obj, inc_obj) {
        (None, None) => None,
        (Some(p), None) => Some(serde_json::Value::Object(p.clone())),
        (None, Some(i)) => Some(serde_json::Value::Object(i.clone())),
        (Some(p), Some(i)) => {
            let mut merged = serde_json::Map::new();
            let mut keys: Vec<String> = p.keys().chain(i.keys()).cloned().collect();
            keys.sort();
            keys.dedup();

            for k in keys {
                match (p.get(&k), i.get(&k)) {
                    (Some(pv), Some(iv)) => {
                        let p_pct = bucket_used_pct(pv);
                        let i_pct = bucket_used_pct(iv);
                        let chosen = match (p_pct, i_pct) {
                            (Some(pp), Some(ip)) => {
                                let p_rst = bucket_resets_at_secs(pv);
                                let i_rst = bucket_resets_at_secs(iv);
                                match (p_rst, i_rst) {
                                    (Some(pr), Some(ir)) => {
                                        if pr <= now_secs || ir > pr + 60 {
                                            iv.clone()
                                        } else if ir + 60 < pr || pp > ip {
                                            pv.clone()
                                        } else {
                                            iv.clone()
                                        }
                                    }
                                    (Some(pr), None) if pr > now_secs && pp > ip => pv.clone(),
                                    _ => {
                                        if pp > ip {
                                            pv.clone()
                                        } else {
                                            iv.clone()
                                        }
                                    }
                                }
                            }
                            (Some(_), None) => pv.clone(),
                            (None, Some(_)) => iv.clone(),
                            (None, None) => continue,
                        };
                        merged.insert(k, chosen);
                    }
                    (Some(pv), None) => {
                        let expired = bucket_resets_at_secs(pv)
                            .map(|r| r <= now_secs)
                            .unwrap_or(false);
                        if !expired && bucket_used_pct(pv).is_some() {
                            merged.insert(k, pv.clone());
                        }
                    }
                    (None, Some(iv)) => {
                        if bucket_used_pct(iv).is_some() {
                            merged.insert(k, iv.clone());
                        }
                    }
                    (None, None) => {}
                }
            }

            if merged.is_empty() {
                None
            } else {
                Some(serde_json::Value::Object(merged))
            }
        }
    }
}

/// Rescata cualquier archivo `.tmp` huérfano dejado por versiones previas (ej. cuando 100% quedó en .tmp)
/// fusionándolo monotónicamente con `claude-rate-limits.json` y limpiando los temporales.
fn rescue_and_cleanup_claude_tmp_files() {
    let dir = config::app_data_dir();
    let out_path = claude_rate_limits_file();
    let Ok(entries) = fs::read_dir(&dir) else {
        return;
    };

    let now_secs = Utc::now().timestamp();
    let mut best_val = fs::read_to_string(&out_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let mut recovered = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("claude-rate-limits.json.") || !name.ends_with(".tmp") {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(tmp_val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let prev_rl = best_val.as_ref().and_then(|v| v.get("rate_limits"));
                let inc_rl = tmp_val.get("rate_limits");
                let merged = merge_claude_rate_limits_json(prev_rl, inc_rl, now_secs);
                if merged.as_ref() != prev_rl {
                    let model = tmp_val
                        .get("model")
                        .cloned()
                        .or_else(|| best_val.as_ref().and_then(|v| v.get("model").cloned()))
                        .unwrap_or(serde_json::Value::Null);
                    best_val = Some(serde_json::json!({
                        "updated_at": Utc::now().to_rfc3339(),
                        "model": model,
                        "rate_limits": merged,
                    }));
                }
                recovered.push(path);
            }
        }
    }
    if !recovered.is_empty() {
        if let Some(val) = best_val {
            if config::write_atomic(&out_path, &val.to_string()).is_ok() {
                for path in recovered {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}

/// Ejecución nativa ultra-rápida (sub-sistema GUI Windows = 0 ventanas de consola) del puente `statusLine`
/// de Claude Code (`growthdock.exe --claude-statusline`).
pub fn run_claude_statusline_bridge() {
    use std::io::Read;

    let mut raw = String::new();
    if std::io::stdin().read_to_string(&mut raw).is_err() || raw.trim().is_empty() {
        println!("GrowthDock Sync");
        return;
    }

    let Ok(data) = serde_json::from_str::<serde_json::Value>(&raw) else {
        println!("GrowthDock Sync");
        return;
    };

    let model_name: Option<String> = data
        .get("model")
        .and_then(|m| {
            m.get("display_name")
                .or_else(|| m.get("id"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .filter(|s| !s.trim().is_empty());

    let out_path = claude_rate_limits_file();
    let prev_val = fs::read_to_string(&out_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let prev_rl = prev_val.as_ref().and_then(|v| v.get("rate_limits"));
    let inc_rl = data
        .get("rate_limits")
        .filter(|v| has_valid_rate_limits_obj(Some(*v)));

    let now = Utc::now();
    let merged_rl = merge_claude_rate_limits_json(prev_rl, inc_rl, now.timestamp());

    let final_model = model_name.clone().or_else(|| {
        prev_val
            .as_ref()
            .and_then(|v| v.get("model"))
            .and_then(|m| m.as_str())
            .map(|s| s.to_string())
    });

    let payload = serde_json::json!({
        "updated_at": now.to_rfc3339(),
        "model": final_model,
        "rate_limits": merged_rl,
    });

    if let Ok(json) = serde_json::to_string(&payload) {
        let _ = config::write_atomic(&out_path, &json);
    }

    let mut parts: Vec<String> = Vec::new();
    if let Some(m) = final_model {
        parts.push(m);
    }
    if let Some(rl) = merged_rl.as_ref().and_then(|v| v.as_object()) {
        if let Some(p5) = rl.get("five_hour").and_then(bucket_used_pct) {
            parts.push(format!("5h: {}%", p5.round() as u32));
        }
        if let Some(p7) = rl.get("seven_day").and_then(bucket_used_pct) {
            parts.push(format!("7d: {}%", p7.round() as u32));
        }
    }

    if parts.is_empty() {
        println!("GrowthDock Sync");
    } else {
        println!("GrowthDock | {}", parts.join(" | "));
    }
}

pub fn install_claude_statusline_bridge() -> Result<String, String> {
    let app_dir = config::app_data_dir();
    fs::create_dir_all(&app_dir)
        .map_err(|e| format!("No se pudo crear la carpeta de GrowthDock: {e}"))?;

    let script_path = claude_bridge_script_path();
    let out_file = claude_rate_limits_file();
    let out_file_ps = out_file.to_string_lossy().replace('\'', "''");

    // Actualizar también el script .ps1 de compatibilidad (por si queda alguna terminal vieja abierta
    // antes de reiniciar Claude Code), con fusión monotónica por `resets_at` y reintentos sin .tmp huérfanos.
    let ps_script = format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$raw = [Console]::In.ReadToEnd()
if (-not $raw) {{ exit 0 }}
try {{
    $data = $raw | ConvertFrom-Json
}} catch {{
    exit 0
}}

$outPath = '{out_file_ps}'
$nowSec = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()

$modelName = $null
if ($data.model) {{
    if ($data.model.display_name) {{ $modelName = [string]$data.model.display_name }}
    elseif ($data.model.id) {{ $modelName = [string]$data.model.id }}
}}

$prevRl = $null
if (Test-Path -LiteralPath $outPath) {{
    try {{
        $prev = Get-Content -LiteralPath $outPath -Raw -Encoding UTF8 | ConvertFrom-Json
        if ($prev -and $null -ne $prev.rate_limits) {{ $prevRl = $prev.rate_limits }}
    }} catch {{}}
}}

$merged = [ordered]@{{}}
$keys = @()
if ($null -ne $prevRl) {{ $keys += ($prevRl.PSObject.Properties | ForEach-Object {{ $_.Name }}) }}
if ($null -ne $data.rate_limits) {{ $keys += ($data.rate_limits.PSObject.Properties | ForEach-Object {{ $_.Name }}) }}
$keys = $keys | Select-Object -Unique

foreach ($k in $keys) {{
    $pv = if ($null -ne $prevRl) {{ $prevRl.$k }} else {{ $null }}
    $iv = if ($null -ne $data.rate_limits) {{ $data.rate_limits.$k }} else {{ $null }}
    $pOk = ($null -ne $pv -and ($null -ne $pv.used_percentage -or $null -ne $pv.used_percent))
    $iOk = ($null -ne $iv -and ($null -ne $iv.used_percentage -or $null -ne $iv.used_percent))
    if ($pOk -and $iOk) {{
        $pp = [double]($(if ($null -ne $pv.used_percentage) {{ $pv.used_percentage }} else {{ $pv.used_percent }}))
        $ip = [double]($(if ($null -ne $iv.used_percentage) {{ $iv.used_percentage }} else {{ $iv.used_percent }}))
        $pr = if ($null -ne $pv.resets_at) {{ [int64]$pv.resets_at }} else {{ 0 }}
        $ir = if ($null -ne $iv.resets_at) {{ [int64]$iv.resets_at }} else {{ 0 }}
        if (($pr -gt 0 -and $pr -le $nowSec) -or ($pr -gt 0 -and $ir -gt ($pr + 60))) {{
            $merged[$k] = $iv
        }} elseif ($pr -gt 0 -and $ir -gt 0 -and ($ir + 60) -lt $pr) {{
            $merged[$k] = $pv
        }} elseif ($pp -gt $ip) {{
            $merged[$k] = $pv
        }} else {{
            $merged[$k] = $iv
        }}
    }} elseif ($iOk) {{
        $merged[$k] = $iv
    }} elseif ($pOk) {{
        $pr = if ($null -ne $pv.resets_at) {{ [int64]$pv.resets_at }} else {{ 0 }}
        if ($pr -eq 0 -or $pr -gt $nowSec) {{ $merged[$k] = $pv }}
    }}
}}

$rateLimitsToSave = if ($merged.Count -gt 0) {{ $merged }} else {{ $null }}
$payload = [ordered]@{{
    updated_at = (Get-Date).ToUniversalTime().ToString('o')
    model = $modelName
    rate_limits = $rateLimitsToSave
}}

try {{
    $json = $payload | ConvertTo-Json -Depth 6 -Compress
    for ($i = 0; $i -lt 5; $i++) {{
        try {{
            [System.IO.File]::WriteAllText($outPath, $json, [System.Text.UTF8Encoding]::new($false))
            break
        }} catch {{
            Start-Sleep -Milliseconds 25
        }}
    }}
}} catch {{}}

$parts = @()
if ($modelName) {{ $parts += $modelName }}
if ($rateLimitsToSave -and $null -ne $rateLimitsToSave['five_hour'] -and $null -ne $rateLimitsToSave['five_hour'].used_percentage) {{
    $p5 = [math]::Round([double]$rateLimitsToSave['five_hour'].used_percentage)
    $parts += "5h: $p5%"
}}
if ($rateLimitsToSave -and $null -ne $rateLimitsToSave['seven_day'] -and $null -ne $rateLimitsToSave['seven_day'].used_percentage) {{
    $p7 = [math]::Round([double]$rateLimitsToSave['seven_day'].used_percentage)
    $parts += "7d: $p7%"
}}
if ($parts.Count -eq 0) {{
    Write-Output "GrowthDock Sync"
}} else {{
    Write-Output ("GrowthDock | " + ($parts -join " | "))
}}
"#
    );

    config::write_atomic(&script_path, &ps_script)?;

    let settings_path = claude_settings_path()
        .ok_or_else(|| "No se encontró el directorio del usuario (~/.claude)".to_string())?;
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear ~/.claude: {e}"))?;
    }

    let mut root = if settings_path.exists() {
        let raw = fs::read_to_string(&settings_path)
            .map_err(|e| format!("No se pudo leer ~/.claude/settings.json: {e}"))?;
        let bak_path = settings_path.with_file_name("settings.json.growthdock.bak");
        if !bak_path.exists() {
            config::write_atomic(&bak_path, &raw)?;
        }
        serde_json::from_str::<serde_json::Value>(&raw)
            .map_err(|e| format!("~/.claude/settings.json no es un JSON válido: {e}"))?
    } else {
        serde_json::json!({})
    };

    let obj = root
        .as_object_mut()
        .ok_or_else(|| "~/.claude/settings.json debe ser un objeto JSON".to_string())?;

    if let Some(existing_sl) = obj.get("statusLine") {
        let is_ours = existing_sl
            .get("command")
            .and_then(|c| c.as_str())
            .map(is_our_claude_statusline_cmd)
            .unwrap_or(false);
        if !is_ours {
            config::write_atomic(&claude_prev_statusline_file(), &existing_sl.to_string())?;
        }
    }

    // Preferir el binario GUI nativo de GrowthDock (`growthdock.exe --claude-statusline`):
    // 0 ventanas de consola (Windows jamás crea conhost/terminal para PE subsystem=WINDOWS) y <3ms de ejecución.
    let cmd = match std::env::current_exe() {
        Ok(exe) if exe.is_file() => {
            format!("\"{}\" {}", exe.to_string_lossy(), CLAUDE_BRIDGE_CLI_FLAG)
        }
        _ => format!(
            "powershell -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File \"{}\"",
            script_path.to_string_lossy()
        ),
    };
    obj.insert(
        "statusLine".to_string(),
        serde_json::json!({
            "type": "command",
            "command": cmd,
        }),
    );

    let serialized = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("Error serializando ~/.claude/settings.json: {e}"))?;
    config::write_atomic(&settings_path, &serialized)?;

    Ok(cmd)
}

pub fn uninstall_claude_statusline_bridge() -> Result<(), String> {
    let Some(settings_path) = claude_settings_path() else {
        return Ok(());
    };
    if !settings_path.exists() {
        return Ok(());
    }

    let raw = fs::read_to_string(&settings_path)
        .map_err(|e| format!("No se pudo leer ~/.claude/settings.json: {e}"))?;
    let mut root = serde_json::from_str::<serde_json::Value>(&raw)
        .map_err(|e| format!("~/.claude/settings.json inválido: {e}"))?;

    if let Some(obj) = root.as_object_mut() {
        let is_ours = obj
            .get("statusLine")
            .and_then(|sl| sl.get("command"))
            .and_then(|c| c.as_str())
            .map(is_our_claude_statusline_cmd)
            .unwrap_or(false);

        if is_ours {
            let prev_path = claude_prev_statusline_file();
            match fs::read_to_string(&prev_path) {
                Ok(raw) => {
                    let previous = serde_json::from_str(&raw)
                        .map_err(|e| format!("No se pudo recuperar el statusLine anterior: {e}"))?;
                    obj.insert("statusLine".into(), previous);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    obj.remove("statusLine");
                }
                Err(e) => return Err(format!("No se pudo leer el statusLine anterior: {e}")),
            }
            let serialized = serde_json::to_string_pretty(&root)
                .map_err(|e| format!("Error serializando settings.json: {e}"))?;
            config::write_atomic(&settings_path, &serialized)?;
            let _ = fs::remove_file(&prev_path);
        }
    }

    let _ = fs::remove_file(claude_rate_limits_file());
    Ok(())
}

struct ClaudeRateBucket {
    label: String,
    tag: String,
    window_hours: f64,
    used_pct: f64,
    resets_at: Option<DateTime<Utc>>,
}

struct ClaudeBridgeSnapshot {
    buckets: Vec<ClaudeRateBucket>,
    model_name: Option<String>,
    updated_at: Option<DateTime<Utc>>,
}

fn read_claude_bridge_snapshot() -> Option<ClaudeBridgeSnapshot> {
    let path = claude_rate_limits_file();
    let raw = fs::read_to_string(&path).ok()?;
    let val = serde_json::from_str::<serde_json::Value>(&raw).ok()?;
    let rl = val.get("rate_limits")?.as_object()?;

    // Extraer dinámicamente TODAS las ventanas que reporte la versión/plan de Claude Code:
    // - Si el plan tiene five_hour + seven_day -> ordena [5h, 7d]
    // - Si el plan (ej. Ultra / Opus 5.5) SOLO tiene seven_day -> devuelve [7d], que se promueve a ventana principal!
    let mut buckets: Vec<ClaudeRateBucket> = Vec::new();
    let known_order = [
        ("five_hour", "Sesión 5 horas", "5h", 5.0),
        ("daily", "Cuota Diaria (24h)", "24h", 24.0),
        ("one_day", "Cuota Diaria (24h)", "24h", 24.0),
        ("seven_day", "Cuota Semanal (7d)", "7d", 168.0),
        ("seven_day_opus", "Semanal Opus (7d)", "7d", 168.0),
        ("seven_day_sonnet", "Semanal Sonnet (7d)", "7d", 168.0),
        ("monthly", "Ciclo Mensual (30d)", "30d", 720.0),
    ];

    let mut seen_keys = Vec::new();
    for (key, label, tag, hours) in known_order {
        if let Some(entry) = rl.get(key) {
            if let Some(pct) = entry
                .get("used_percentage")
                .or_else(|| entry.get("used_percent"))
                .and_then(|v| v.as_f64())
            {
                let resets = entry.get("resets_at").and_then(parse_timestamp_value);
                buckets.push(ClaudeRateBucket {
                    label: label.to_string(),
                    tag: tag.to_string(),
                    window_hours: hours,
                    used_pct: pct.clamp(0.0, 100.0),
                    resets_at: resets,
                });
                seen_keys.push(key);
            }
        }
    }

    // Cualquier otra clave futura en rate_limits que agregue Anthropic en nuevas versiones
    for (k, entry) in rl {
        if seen_keys.contains(&k.as_str()) {
            continue;
        }
        if let Some(pct) = entry
            .get("used_percentage")
            .or_else(|| entry.get("used_percent"))
            .and_then(|v| v.as_f64())
        {
            let resets = entry.get("resets_at").and_then(parse_timestamp_value);
            let hours = if k.contains("hour") {
                5.0
            } else if k.contains("month") {
                720.0
            } else if k.contains("day") && !k.contains("seven") {
                24.0
            } else {
                168.0
            };
            buckets.push(ClaudeRateBucket {
                label: label_for_window_hours(hours),
                tag: tag_for_window_hours(hours),
                window_hours: hours,
                used_pct: pct.clamp(0.0, 100.0),
                resets_at: resets,
            });
        }
    }

    if buckets.is_empty() {
        return None;
    }

    let model_name = val
        .get("model")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let updated_at = val.get("updated_at").and_then(parse_timestamp_value);

    Some(ClaudeBridgeSnapshot {
        buckets,
        model_name,
        updated_at,
    })
}

// ==================== PUENTE OFICIAL HOOK AFTERMODEL DE GEMINI CLI ====================
fn gemini_usage_log_file() -> PathBuf {
    config::app_data_dir().join(GEMINI_USAGE_LOG_FILE_NAME)
}

fn gemini_settings_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".gemini").join("settings.json"))
}

pub fn is_gemini_bridge_installed() -> bool {
    let Some(settings_path) = gemini_settings_path() else {
        return false;
    };
    let Ok(raw) = fs::read_to_string(&settings_path) else {
        return false;
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return false;
    };
    root.pointer("/hooks/AfterModel")
        .and_then(|value| value.as_array())
        .is_some_and(|groups| {
            groups.iter().any(|group| {
                group
                    .get("hooks")
                    .and_then(|h| h.as_array())
                    .is_some_and(|hooks| hooks.iter().any(is_gemini_hook))
            })
        })
}

fn is_gemini_hook(hook: &serde_json::Value) -> bool {
    hook.get("name").and_then(|name| name.as_str()) == Some(GEMINI_HOOK_NAME)
        || hook
            .get("command")
            .and_then(|cmd| cmd.as_str())
            .is_some_and(|cmd| cmd.contains(GEMINI_BRIDGE_SCRIPT_NAME))
}

// Un mismo grupo AfterModel puede contener comandos de otras aplicaciones.
fn remove_gemini_hooks(groups: &mut Vec<serde_json::Value>) -> bool {
    let mut changed = false;
    groups.retain_mut(|group| {
        let Some(hooks) = group.get_mut("hooks").and_then(|h| h.as_array_mut()) else {
            return true;
        };
        let before = hooks.len();
        hooks.retain(|hook| !is_gemini_hook(hook));
        changed |= hooks.len() != before;
        before == 0 || !hooks.is_empty()
    });
    changed
}

pub fn install_gemini_cli_bridge() -> Result<String, String> {
    let app_dir = config::app_data_dir();
    fs::create_dir_all(&app_dir)
        .map_err(|e| format!("No se pudo crear la carpeta de GrowthDock: {e}"))?;

    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let settings_path = gemini_settings_path()
        .ok_or_else(|| "No se encontró el directorio del usuario (~/.gemini)".to_string())?;
    if let Some(parent) = settings_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("No se pudo crear ~/.gemini: {e}"))?;
    }

    let mut root = if settings_path.exists() {
        let raw = fs::read_to_string(&settings_path)
            .map_err(|e| format!("No se pudo leer ~/.gemini/settings.json: {e}"))?;
        let bak_path = settings_path.with_file_name("settings.json.growthdock.bak");
        if !bak_path.exists() {
            config::write_atomic(&bak_path, &raw)?;
        }
        serde_json::from_str::<serde_json::Value>(&raw)
            .map_err(|e| format!("~/.gemini/settings.json no es un JSON válido: {e}"))?
    } else {
        serde_json::json!({})
    };

    let obj = root
        .as_object_mut()
        .ok_or_else(|| "~/.gemini/settings.json debe ser un objeto JSON".to_string())?;

    let hooks_obj = obj
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}))
        .as_object_mut()
        .ok_or_else(|| {
            "El campo 'hooks' en ~/.gemini/settings.json debe ser un objeto".to_string()
        })?;

    let after_model = hooks_obj
        .entry("AfterModel")
        .or_insert_with(|| serde_json::json!([]))
        .as_array_mut()
        .ok_or_else(|| "El campo 'hooks.AfterModel' debe ser un arreglo".to_string())?;

    // Eliminar cualquier registro previo de GrowthDock antes de insertar el actualizado
    remove_gemini_hooks(after_model);

    let cmd = format!("\"{}\" --gemini-after-model", executable.display());
    after_model.push(serde_json::json!({
        "matcher": "*",
        "sequential": false,
        "hooks": [
            {
                "name": GEMINI_HOOK_NAME,
                "type": "command",
                "command": cmd,
                "timeout": 5000,
                "description": "Contador ligero de uso Gemini CLI para GrowthDock"
            }
        ]
    }));

    let serialized = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("Error serializando ~/.gemini/settings.json: {e}"))?;
    config::write_atomic(&settings_path, &serialized)?;

    logger::info(
        "ai",
        "Hook AfterModel de Gemini CLI instalado correctamente",
    );
    Ok(executable.to_string_lossy().to_string())
}

pub fn uninstall_gemini_cli_bridge() -> Result<(), String> {
    let Some(settings_path) = gemini_settings_path() else {
        return Ok(());
    };
    if !settings_path.exists() {
        return Ok(());
    }

    let raw = fs::read_to_string(&settings_path)
        .map_err(|e| format!("No se pudo leer ~/.gemini/settings.json: {e}"))?;
    let mut root = serde_json::from_str::<serde_json::Value>(&raw)
        .map_err(|e| format!("~/.gemini/settings.json inválido: {e}"))?;

    if let Some(after_model) = root
        .get_mut("hooks")
        .and_then(|h| h.get_mut("AfterModel"))
        .and_then(|a| a.as_array_mut())
    {
        if remove_gemini_hooks(after_model) {
            let serialized = serde_json::to_string_pretty(&root)
                .map_err(|e| format!("Error serializando ~/.gemini/settings.json: {e}"))?;
            config::write_atomic(&settings_path, &serialized)?;
            logger::info("ai", "Hook AfterModel de Gemini CLI desinstalado");
        }
    }

    Ok(())
}

// AfterModel añade un registro por llamada. Leemos solo las líneas nuevas,
// sin volver a interpretar el historial en cada actualización del monitor.
#[derive(Default)]
struct GeminiLog {
    offset: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
    times: Vec<DateTime<Utc>>,
    latest_model: Option<String>,
}

impl GeminiLog {
    fn read(&mut self, path: &Path, since: DateTime<Utc>) -> std::io::Result<()> {
        use std::io::{Seek, SeekFrom};
        let mut file = File::open(path)?;
        let meta = file.metadata()?;
        let modified = meta.modified().ok();
        let created = meta.created().ok();
        if self.created != created
            || meta.len() < self.offset
            || (meta.len() == self.offset && modified != self.modified)
        {
            *self = Self::default();
        }
        self.modified = modified;
        self.created = created;
        self.times.retain(|t| *t >= since);
        if self.times.is_empty() {
            self.latest_model = None;
        }
        if meta.len() == self.offset {
            return Ok(());
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut reader = BufReader::new(file);
        let mut line = Vec::new();
        loop {
            line.clear();
            let length = reader.read_until(b'\n', &mut line)?;
            // Un proceso puede estar escribiendo aún el último registro.
            if length == 0 || line.last() != Some(&b'\n') {
                break;
            }
            self.offset += length as u64;
            let Ok(val) = serde_json::from_slice::<serde_json::Value>(&line) else {
                continue;
            };
            let Some(ts) = val.get("ts").and_then(parse_timestamp_value) else {
                continue;
            };
            if ts < since {
                continue;
            }
            self.times.push(ts);
            self.latest_model = val["model"].as_str().map(str::to_owned);
        }
        Ok(())
    }
}

fn format_plan_type(plan: &str) -> String {
    match plan.trim().to_ascii_lowercase().as_str() {
        "plus" => "ChatGPT Plus".to_string(),
        "pro" => "ChatGPT Pro".to_string(),
        "team" => "ChatGPT Team".to_string(),
        "enterprise" => "ChatGPT Enterprise".to_string(),
        "free" => "ChatGPT Free".to_string(),
        other if !other.is_empty() => format!("Codex ({other})"),
        _ => "ChatGPT Plus / Pro".to_string(),
    }
}

#[derive(Clone)]
struct CodexRateSnapshot {
    event_time: DateTime<Utc>,
    primary_pct: Option<f64>,
    primary_resets_at: Option<DateTime<Utc>>,
    primary_window_hours: Option<f64>,
    secondary_pct: Option<f64>,
    secondary_resets_at: Option<DateTime<Utc>>,
    secondary_window_hours: Option<f64>,
    plan_type: Option<String>,
}

impl CodexRateSnapshot {
    fn parse(rl: &serde_json::Value, event_time: DateTime<Utc>) -> Option<Self> {
        // Una cuota específica de un modelo no sustituye al límite general.
        if rl
            .get("limit_id")
            .or_else(|| rl.get("limitId"))
            .and_then(|v| v.as_str())
            .is_some_and(|id| !id.eq_ignore_ascii_case("codex"))
        {
            return None;
        }
        let bucket = |name: &str, min_hours: f64| {
            let entry = &rl[name];
            let pct = entry
                .get("usedPercent")
                .or_else(|| entry.get("used_percent"))
                .and_then(|v| v.as_f64())
                .filter(|v| (0.0..=100.0).contains(v));
            let reset = entry
                .get("resetsAt")
                .or_else(|| entry.get("resets_at"))
                .and_then(parse_timestamp_value);
            let hours = entry
                .get("windowDurationMins")
                .or_else(|| entry.get("window_minutes"))
                .and_then(|v| v.as_f64())
                .map(|m| (m / 60.0).max(min_hours));
            (pct, reset, hours)
        };
        let (primary_pct, primary_resets_at, primary_window_hours) = bucket("primary", 0.5);
        let (secondary_pct, secondary_resets_at, secondary_window_hours) = bucket("secondary", 1.0);
        if primary_pct.is_none() && secondary_pct.is_none() {
            return None;
        }
        Some(Self {
            event_time,
            primary_pct,
            primary_resets_at,
            primary_window_hours,
            secondary_pct,
            secondary_resets_at,
            secondary_window_hours,
            plan_type: rl
                .get("planType")
                .or_else(|| rl.get("plan_type"))
                .and_then(|v| v.as_str())
                .map(format_plan_type),
        })
    }
}

const CODEX_TAIL_BYTES: u64 = 256 * 1024;
const CODEX_RECENT_FILES: usize = 4;

fn read_codex_tail(
    file: &mut (impl std::io::Read + std::io::Seek),
    len: u64,
) -> std::io::Result<Option<CodexRateSnapshot>> {
    use std::io::{Read, SeekFrom};
    let start = len.saturating_sub(CODEX_TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut tail = Vec::with_capacity((len - start) as usize);
    file.take(len - start).read_to_end(&mut tail)?;
    const KEY: &[u8] = b"\"rate_limits\"";
    // Una línea incompleta al inicio o al final no invalida la lectura anterior.
    for line in tail.rsplit(|b| *b == b'\n') {
        if line.len() > 32 * 1024 || !line.windows(KEY.len()).any(|s| s == KEY) {
            continue;
        }
        let Ok(event) = serde_json::from_slice::<serde_json::Value>(line) else {
            continue;
        };
        let payload = &event["payload"];
        if payload["type"] != "token_count" {
            continue;
        }
        if let Some(rate) = parse_timestamp_value(&event["timestamp"])
            .and_then(|time| CodexRateSnapshot::parse(&payload["rate_limits"], time))
        {
            return Ok(Some(rate));
        }
    }
    Ok(None)
}

struct SessionRate {
    path: PathBuf,
    modified: DateTime<Utc>,
    len: u64,
    rate: Option<CodexRateSnapshot>,
}

// Conservar solo las cuotas y metadatos, nunca el contenido de las conversaciones.
fn recent_codex_rate(
    files: &[(PathBuf, DateTime<Utc>)],
    cache: &mut Vec<SessionRate>,
) -> Option<CodexRateSnapshot> {
    let mut next = Vec::with_capacity(CODEX_RECENT_FILES);
    for (path, modified) in files.iter().take(CODEX_RECENT_FILES) {
        let Ok(meta) = fs::metadata(path) else {
            continue;
        };
        let len = meta.len();
        if let Some(index) = cache.iter().position(|entry| {
            entry.path == *path && entry.modified == *modified && entry.len == len
        }) {
            next.push(cache.swap_remove(index));
            continue;
        }
        let Ok(mut file) = File::open(path) else {
            continue;
        };
        let Ok(rate) = read_codex_tail(&mut file, len) else {
            continue;
        };
        next.push(SessionRate {
            path: path.clone(),
            modified: *modified,
            len,
            rate,
        });
    }
    *cache = next;
    cache
        .iter()
        .filter_map(|entry| entry.rate.as_ref())
        .max_by_key(|rate| rate.event_time)
        .cloned()
}

fn scan_codex_local() -> LocalAiTelemetry {
    let now = Utc::now();
    let cutoff_5h = now - Duration::hours(5);
    let cutoff_24h = now - Duration::hours(24);
    let cutoff_7d = now - Duration::days(7);

    let Some(home) = dirs::home_dir() else {
        return empty_telemetry("codex", "Carpeta de usuario no disponible");
    };
    let codex_dir = crate::ai_integrations::codex_home().unwrap_or_else(|| home.join(".codex"));
    if !codex_dir.exists() {
        return empty_telemetry("codex", "No se detectó ~/.codex en esta PC");
    }

    let mut files = Vec::new();
    collect_recent_files(
        &codex_dir.join("sessions"),
        5,
        Some("jsonl"),
        cutoff_7d,
        &mut files,
    );
    files.sort_by_key(|f| std::cmp::Reverse(f.1));

    let latest_activity = files.first().map(|(_, t)| *t);
    let count = |since| files.iter().take_while(|(_, time)| *time >= since).count() as u32;
    let sessions_5h = count(cutoff_5h);
    let sessions_24h = count(cutoff_24h);
    let sessions_7d = files.len() as u32;
    static SESSION_RATES: Mutex<Vec<SessionRate>> = Mutex::new(Vec::new());
    let local = {
        let mut cache = SESSION_RATES
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recent_codex_rate(&files, &mut cache)
    };
    let best_rate = local;
    let last_measurement = best_rate.as_ref().map(|rate| rate.event_time);

    // Evaluar si los rate_limits detectados siguen vigentes y adaptar dinámicamente 1 o 2 ventanas
    let (
        primary_label,
        primary_used_pct,
        primary_resets_at,
        primary_window_hours,
        secondary_label,
        secondary_used_pct,
        secondary_resets_at,
        secondary_window_hours,
        detected_windows,
        plan_detected,
        sync_mode,
        summary,
    ) = if let Some(rate) = best_rate {
        let p_hours = rate.primary_window_hours.unwrap_or(5.0);
        let p_expired = rate.primary_resets_at.map(|r| now >= r).unwrap_or(false);
        let p_pct = if p_expired {
            Some(0.0)
        } else {
            rate.primary_pct
        };
        // Si ya expiró, devolver None en lugar de (now + 5h) para no regenerar un timestamp nuevo cada 30s
        let p_reset = if p_expired {
            None
        } else {
            rate.primary_resets_at.map(|d| d.to_rfc3339())
        };

        let s_hours = rate.secondary_window_hours.unwrap_or(168.0);
        let s_expired = rate.secondary_resets_at.map(|r| now >= r).unwrap_or(false);
        let s_pct = if s_expired {
            Some(0.0)
        } else {
            rate.secondary_pct
        };
        let s_reset = if s_expired {
            None
        } else {
            rate.secondary_resets_at.map(|d| d.to_rfc3339())
        };

        // Si el plan de Codex solo reporta secondary (sin ventana 5h), promoverlo a primary
        if p_pct.is_none() && s_pct.is_some() {
            (
                Some(label_for_window_hours(s_hours)),
                s_pct,
                s_reset,
                Some(s_hours),
                None,
                None,
                None,
                None,
                vec![tag_for_window_hours(s_hours)],
                rate.plan_type,
                "exact-server".to_string(),
                format!(
                    "Cuota comunicada por Codex · {} sesiones en 7d",
                    sessions_7d
                ),
            )
        } else {
            let mut wins = Vec::new();
            if p_pct.is_some() {
                wins.push(tag_for_window_hours(p_hours));
            }
            if s_pct.is_some() {
                wins.push(tag_for_window_hours(s_hours));
            }
            (
                p_pct.map(|_| label_for_window_hours(p_hours)),
                p_pct,
                p_reset,
                p_pct.map(|_| p_hours),
                s_pct.map(|_| label_for_window_hours(s_hours)),
                s_pct,
                s_reset,
                s_pct.map(|_| s_hours),
                wins,
                rate.plan_type,
                "exact-server".to_string(),
                format!(
                    "Cuota comunicada por Codex · {} sesiones en 7d",
                    sessions_7d
                ),
            )
        }
    } else {
        (
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Vec::new(),
            None,
            "local-sessions".to_string(),
            format!("~/.codex/sessions ({} sesiones en 7d)", sessions_7d),
        )
    };

    LocalAiTelemetry {
        provider: "codex".to_string(),
        detected: true,
        sync_mode,
        bridge_installed: false,
        cli_version: None,
        detected_windows,
        data_dir: Some(codex_dir.to_string_lossy().to_string()),
        plan_detected,
        model_latest: None,
        primary_label,
        primary_used_pct,
        primary_resets_at,
        primary_window_hours,
        secondary_label,
        secondary_used_pct,
        secondary_resets_at,
        secondary_window_hours,
        sessions_last_5h: sessions_5h,
        sessions_last_24h: sessions_24h,
        sessions_last_7d: sessions_7d,
        // Las cuotas no son contadores de mensajes o tokens.
        messages_last_5h: 0,
        messages_last_24h: 0,
        messages_last_7d: 0,
        tokens_last_5h: 0,
        tokens_last_24h: 0,
        tokens_last_7d: 0,
        weighted_tokens_5h: 0.0,
        weighted_tokens_7d: 0.0,
        last_activity_at: last_measurement.or(latest_activity).map(|d| d.to_rfc3339()),
        source_summary: summary,
        synced_at: now.to_rfc3339(),
    }
}

fn scan_claude_code_local() -> LocalAiTelemetry {
    let now = Utc::now();
    let Some(home) = dirs::home_dir() else {
        return empty_telemetry("claude-code", "Carpeta de usuario no disponible");
    };
    let claude_dir = home.join(".claude");
    if !claude_dir.exists() {
        return empty_telemetry("claude-code", "No se detectó ~/.claude en esta PC");
    }

    // statusLine proporciona la cuota. No recorrer los proyectos ni abrir conversaciones.
    let latest_activity: Option<DateTime<Utc>> = None;
    let latest_model: Option<String> = None;
    let block_reset_iso: Option<String> = None;

    let bridge_installed = is_claude_bridge_installed();
    let bridge_snapshot = read_claude_bridge_snapshot();

    let (
        sync_mode,
        primary_label,
        primary_used_pct,
        primary_resets_at,
        primary_window_hours,
        secondary_label,
        secondary_used_pct,
        secondary_resets_at,
        secondary_window_hours,
        detected_windows,
        final_model,
        final_activity,
        summary,
    ) = if let Some(snap) = bridge_snapshot {
        // Adaptar dinámicamente las ventanas que realmente reportó la versión/plan de Claude Code:
        // Si solo existe `seven_day` (ej. Opus 5.5 / Ultra sin límite de 5h), se promueve a ventana principal!
        let b0 = &snap.buckets[0];
        let p_expired = b0.resets_at.map(|r| now >= r).unwrap_or(false);
        let p_pct = if p_expired { 0.0 } else { b0.used_pct };
        // Si ya expiró, devolver None para no regenerar un timestamp distinto cada 30s
        let p_reset = if p_expired {
            None
        } else {
            b0.resets_at.map(|d| d.to_rfc3339()).or(block_reset_iso)
        };

        let (s_label, s_pct, s_reset, s_hours) = if let Some(b1) = snap.buckets.get(1) {
            let s_exp = b1.resets_at.map(|r| now >= r).unwrap_or(false);
            let pct = if s_exp { 0.0 } else { b1.used_pct };
            let rst = if s_exp {
                None
            } else {
                b1.resets_at.map(|d| d.to_rfc3339())
            };
            (
                Some(b1.label.clone()),
                Some(pct),
                rst,
                Some(b1.window_hours),
            )
        } else {
            (None, None, None, None)
        };

        let det_wins: Vec<String> = snap.buckets.iter().map(|b| b.tag.clone()).collect();
        let act = snap.updated_at;

        let win_desc = det_wins.join(" + ");
        (
            "exact-server".to_string(),
            Some(b0.label.clone()),
            Some(p_pct),
            p_reset,
            Some(b0.window_hours),
            s_label,
            s_pct,
            s_reset,
            s_hours,
            det_wins,
            snap.model_name.or(latest_model),
            act,
            format!("Cuota oficial exacta vía statusLine de Claude Code (ventanas: {win_desc})"),
        )
    } else if bridge_installed {
        (
            "bridge-waiting".to_string(),
            None,
            None,
            block_reset_iso,
            Some(5.0),
            None,
            None,
            None,
            Some(168.0),
            Vec::new(),
            latest_model,
            latest_activity,
            "Puente statusLine activo · envía 1 mensaje en Claude Code para sincronizar el % exacto"
                .to_string(),
        )
    } else {
        (
            "bridge-needed".to_string(),
            None,
            None,
            block_reset_iso,
            Some(5.0),
            None,
            None,
            None,
            Some(168.0),
            Vec::new(),
            latest_model,
            latest_activity,
            "Activa el puente oficial statusLine para leer el % exacto de /usage de Claude Code"
                .to_string(),
        )
    };

    LocalAiTelemetry {
        provider: "claude-code".to_string(),
        detected: true,
        sync_mode,
        bridge_installed,
        cli_version: None,
        detected_windows,
        data_dir: Some(claude_dir.to_string_lossy().to_string()),
        plan_detected: None,
        model_latest: final_model,
        primary_label,
        primary_used_pct,
        primary_resets_at,
        primary_window_hours,
        secondary_label,
        secondary_used_pct,
        secondary_resets_at,
        secondary_window_hours,
        sessions_last_5h: 0,
        sessions_last_24h: 0,
        sessions_last_7d: 0,
        messages_last_5h: 0,
        messages_last_24h: 0,
        messages_last_7d: 0,
        tokens_last_5h: 0,
        tokens_last_24h: 0,
        tokens_last_7d: 0,
        weighted_tokens_5h: 0.,
        weighted_tokens_7d: 0.,
        last_activity_at: final_activity.map(|d| d.to_rfc3339()),
        source_summary: summary,
        synced_at: now.to_rfc3339(),
    }
}

// El modo auxiliar no arranca Tauri y no conserva mensajes, rutas ni credenciales.
pub fn run_google_meter(flag: &str) {
    use std::io::Read;
    let mut input = Vec::new();
    let _ = std::io::stdin()
        .take(8 * 1024 * 1024)
        .read_to_end(&mut input);
    let payload = serde_json::from_slice::<serde_json::Value>(&input).ok();
    if flag == "--gemini-after-model" {
        if let Some(v) = payload {
            let model = v
                .pointer("/llm_request/model")
                .or_else(|| v.get("model"))
                .and_then(|v| v.as_str())
                .filter(|s| {
                    s.len() < 128
                        && s.chars()
                            .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
                });
            let entry = serde_json::json!({"ts":Utc::now().to_rfc3339(),"model":model});
            let _ = fs::create_dir_all(config::app_data_dir());
            if let Ok(mut f) = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(gemini_usage_log_file())
            {
                let _ = f.write_all(format!("{entry}\n").as_bytes());
            }
        }
        println!("{{}}");
        return;
    }
    let Some(snap) = payload.as_ref().and_then(parse_agy_status) else {
        println!();
        return;
    };
    let path = config::app_data_dir().join("antigravity-quota.json");
    let old = fs::read(&path)
        .ok()
        .and_then(|s| serde_json::from_slice::<AgyGeminiSnapshot>(&s).ok());
    let mut compare = snap.clone();
    if let Some(s) = &old {
        compare.measured_at = s.measured_at;
    }
    if old.as_ref() != Some(&compare) {
        if let Ok(data) = serde_json::to_string(&snap) {
            let _ = config::write_atomic(&path, &data);
        }
    }
    let mut fields = Vec::new();
    for (tag, pct) in [
        ("5h", snap.five_hour_used_pct),
        ("7d", snap.weekly_used_pct),
    ] {
        if let Some(value) = pct {
            fields.push(format!("{tag} {value:.0}%"));
        }
    }
    println!("Gemini | {} usado", fields.join(" | "));
}

fn parse_agy_status(value: &serde_json::Value) -> Option<AgyGeminiSnapshot> {
    let mut snap = AgyGeminiSnapshot {
        measured_at: Utc::now(),
        five_hour_used_pct: None,
        weekly_used_pct: None,
        five_hour_resets_at: None,
        weekly_resets_at: None,
    };
    for (key, bucket) in value.get("quota")?.as_object()? {
        let key = key.to_ascii_lowercase();
        if !key.contains("gemini") || bucket.get("disabled").and_then(|b| b.as_bool()) == Some(true)
        {
            continue;
        }
        let Some(fraction) = bucket["remaining_fraction"]
            .as_f64()
            .filter(|n| (0.0..=1.0).contains(n))
        else {
            continue;
        };
        let reset = parse_timestamp_value(&bucket["reset_time"]);
        let used = Some((1. - fraction) * 100.);
        if key.contains("weekly") || key.contains("7d") {
            snap.weekly_used_pct = used;
            snap.weekly_resets_at = reset;
        } else if key.contains("5h") || key.contains("five_hour") || key.contains("five-hour") {
            snap.five_hour_used_pct = used;
            snap.five_hour_resets_at = reset;
        }
    }
    (snap.weekly_used_pct.is_some() || snap.five_hour_used_pct.is_some()).then_some(snap)
}

fn scan_gemini_cli() -> LocalAiTelemetry {
    let now = Utc::now();
    let mut tel = empty_telemetry(
        "gemini",
        "Conecta AfterModel para contar solicitudes de Gemini CLI.",
    );
    tel.bridge_installed = is_gemini_bridge_installed();
    tel.detected = tel.bridge_installed;
    if !tel.bridge_installed {
        return tel;
    }
    tel.sync_mode = "cli-hook".into();
    tel.source_summary = "Solicitudes registradas en las últimas 24 h".into();
    static LOG: OnceLock<Mutex<GeminiLog>> = OnceLock::new();
    let mut log = LOG
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Err(error) = log.read(&gemini_usage_log_file(), now - Duration::hours(24)) {
        tel.sync_mode = "bridge-waiting".into();
        tel.source_summary = if error.kind() == std::io::ErrorKind::NotFound {
            "Esperando la primera solicitud".into()
        } else {
            "No se pudo leer el registro de Gemini CLI".into()
        };
        return tel;
    }
    tel.messages_last_24h = log.times.len() as u64;
    tel.model_latest = log.latest_model.clone();
    tel.last_activity_at = log.times.iter().max().map(|t| t.to_rfc3339());
    tel
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct AgyGeminiSnapshot {
    measured_at: DateTime<Utc>,
    five_hour_used_pct: Option<f64>,
    five_hour_resets_at: Option<DateTime<Utc>>,
    weekly_used_pct: Option<f64>,
    weekly_resets_at: Option<DateTime<Utc>>,
}

/// Antigravity solo se inicia por petición explícita. En los demás casos
/// se reutiliza la última lectura con su fecha original.
#[cfg(windows)]
fn query_antigravity_usage_live(mode: ScanMode) -> Option<AgyGeminiSnapshot> {
    use std::io::Read;
    use std::sync::mpsc;

    let cache = AGY_USAGE_CACHE.get_or_init(|| Mutex::new(None));
    let cached_fallback = cache
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(_, s)| s.clone()));
    if !begin_manual_query(mode, &AGY_USAGE_LAST_ATTEMPT) {
        return cached_fallback;
    }
    let Some(agy_exe) = find_agy_executable() else {
        return cached_fallback;
    };
    let Ok(mut child) = background_cli(&agy_exe).args(["usage", "--json"]).spawn() else {
        return cached_fallback;
    };

    let Some(stdout_pipe) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return cached_fallback;
    };

    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let mut buf = String::new();
        if stdout_pipe
            .take(1024 * 1024)
            .read_to_string(&mut buf)
            .is_ok()
        {
            let _ = tx.send(buf);
        }
    });

    let stdout = match rx.recv_timeout(std::time::Duration::from_secs(9)) {
        Ok(s) => {
            // Un CLI puede cerrar stdout antes de terminar. No bloquear los
            // siguientes ciclos de sincronización esperando al proceso.
            for _ in 0..10 {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if !matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.kill();
                let _ = child.wait();
            }
            s
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return cached_fallback;
        }
    };

    let Ok(val) = serde_json::from_str::<serde_json::Value>(stdout.trim()) else {
        return cached_fallback;
    };
    let Some(groups) = val
        .get("command")
        .and_then(|c| c.get("data"))
        .and_then(|d| d.get("groups"))
        .and_then(|g| g.as_array())
    else {
        return cached_fallback;
    };

    let Some(gemini_group) = groups.iter().find(|g| {
        g.get("name")
            .and_then(|n| n.as_str())
            .map(|n| n.to_ascii_lowercase().contains("gemini"))
            .unwrap_or(false)
    }) else {
        return cached_fallback;
    };

    let Some(buckets) = gemini_group.get("buckets").and_then(|b| b.as_array()) else {
        return cached_fallback;
    };
    let mut five_hour_used_pct: Option<f64> = None;
    let mut five_hour_resets_at: Option<DateTime<Utc>> = None;
    let mut weekly_used_pct: Option<f64> = None;
    let mut weekly_resets_at: Option<DateTime<Utc>> = None;

    for b in buckets {
        let win = b
            .get("window")
            .and_then(|w| w.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let id = b
            .get("id")
            .and_then(|i| i.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let Some(rem_frac) = b
            .get("remaining_fraction")
            .and_then(|v| v.as_f64())
            .filter(|v| (0.0..=1.0).contains(v))
        else {
            continue;
        };
        let used_pct = ((1.0 - rem_frac) * 100.0).clamp(0.0, 100.0);
        let reset = b.get("reset_time").and_then(parse_timestamp_value);

        if win == "5h" || id.contains("5h") {
            five_hour_used_pct = Some(used_pct);
            five_hour_resets_at = reset;
        } else if win == "weekly" || id.contains("weekly") {
            weekly_used_pct = Some(used_pct);
            weekly_resets_at = reset;
        }
    }

    if five_hour_used_pct.is_none() && weekly_used_pct.is_none() {
        return cached_fallback;
    }

    let snap = AgyGeminiSnapshot {
        measured_at: Utc::now(),
        five_hour_used_pct,
        five_hour_resets_at,
        weekly_used_pct,
        weekly_resets_at,
    };

    if let Ok(mut guard) = cache.lock() {
        let changed_val = match &*guard {
            Some((_, prev)) => {
                prev.five_hour_used_pct.map(|v| v.round())
                    != snap.five_hour_used_pct.map(|v| v.round())
                    || prev.weekly_used_pct.map(|v| v.round())
                        != snap.weekly_used_pct.map(|v| v.round())
            }
            None => true,
        };
        if changed_val {
            logger::info(
                "ai",
                format!(
                    "Antigravity CLI (agy usage) live: 5h={:?}% usado, weekly={:?}% usado",
                    snap.five_hour_used_pct.map(|v| (v * 10.0).round() / 10.0),
                    snap.weekly_used_pct.map(|v| (v * 10.0).round() / 10.0)
                ),
            );
        }
        *guard = Some((Utc::now(), snap.clone()));
    }

    Some(snap)
}

#[cfg(not(windows))]
fn query_antigravity_usage_live(_mode: ScanMode) -> Option<AgyGeminiSnapshot> {
    None
}

fn scan_antigravity(mode: ScanMode) -> LocalAiTelemetry {
    let now = Utc::now();
    let installed = crate::ai_integrations::agy_installed();
    let local = fs::read(config::app_data_dir().join("antigravity-quota.json"))
        .ok()
        .and_then(|data| serde_json::from_slice::<AgyGeminiSnapshot>(&data).ok());
    let query_mode = if installed { ScanMode::Local } else { mode };
    let agy = query_antigravity_usage_live(query_mode)
        .into_iter()
        .chain(local)
        .max_by_key(|a| a.measured_at);
    if let Some(agy) = agy {
        let p_expired = agy.five_hour_resets_at.map(|r| now >= r).unwrap_or(false);
        let p_pct = if p_expired {
            Some(0.0)
        } else {
            agy.five_hour_used_pct
        };
        let p_reset = if p_expired {
            None
        } else {
            agy.five_hour_resets_at.map(|d| d.to_rfc3339())
        };

        let w_expired = agy.weekly_resets_at.map(|r| now >= r).unwrap_or(false);
        let w_pct = if w_expired {
            Some(0.0)
        } else {
            agy.weekly_used_pct
        };
        let w_reset = if w_expired {
            None
        } else {
            agy.weekly_resets_at.map(|d| d.to_rfc3339())
        };

        let (
            primary_label,
            primary_used_pct,
            primary_resets_at,
            primary_window_hours,
            secondary_label,
            secondary_used_pct,
            secondary_resets_at,
            secondary_window_hours,
            detected_windows,
        ) = if p_pct.is_some() && w_pct.is_some() {
            (
                Some("Ventana 5 horas".to_string()),
                p_pct,
                p_reset,
                Some(5.0),
                Some("Cuota Semanal (7d)".to_string()),
                w_pct,
                w_reset,
                Some(168.0),
                vec!["5h".to_string(), "7d".to_string()],
            )
        } else if w_pct.is_some() {
            (
                Some("Cuota Semanal (7d)".to_string()),
                w_pct,
                w_reset,
                Some(168.0),
                None,
                None,
                None,
                None,
                vec!["7d".to_string()],
            )
        } else {
            (
                Some("Ventana 5 horas".to_string()),
                p_pct,
                p_reset,
                Some(5.0),
                None,
                None,
                None,
                None,
                vec!["5h".to_string()],
            )
        };

        return LocalAiTelemetry {
            provider: "antigravity".into(),
            detected: true,
            sync_mode: "exact-server".into(),
            bridge_installed: installed,
            cli_version: None,
            detected_windows,
            data_dir: None,
            plan_detected: Some("Antigravity · Gemini".to_string()),
            model_latest: None,
            primary_label,
            primary_used_pct,
            primary_resets_at,
            primary_window_hours,
            secondary_label,
            secondary_used_pct,
            secondary_resets_at,
            secondary_window_hours,
            sessions_last_5h: 0,
            sessions_last_24h: 0,
            sessions_last_7d: 0,
            messages_last_5h: 0,
            messages_last_24h: 0,
            messages_last_7d: 0,
            tokens_last_5h: 0,
            tokens_last_24h: 0,
            tokens_last_7d: 0,
            weighted_tokens_5h: 0.0,
            weighted_tokens_7d: 0.0,
            last_activity_at: Some(agy.measured_at.to_rfc3339()),
            source_summary: "Última cuota de Gemini comunicada por Antigravity".to_string(),
            synced_at: now.to_rfc3339(),
        };
    }

    let mut tel = empty_telemetry(
        "antigravity",
        "Sin lectura de la cuota de Gemini en Antigravity",
    );
    tel.bridge_installed = installed;
    tel.detected = installed;
    tel
}

fn empty_telemetry(provider: &str, summary: &str) -> LocalAiTelemetry {
    LocalAiTelemetry {
        provider: provider.to_string(),
        detected: false,
        sync_mode: "manual".to_string(),
        bridge_installed: false,
        cli_version: None,
        detected_windows: Vec::new(),
        data_dir: None,
        plan_detected: None,
        model_latest: None,
        primary_label: None,
        primary_used_pct: None,
        primary_resets_at: None,
        primary_window_hours: None,
        secondary_label: None,
        secondary_used_pct: None,
        secondary_resets_at: None,
        secondary_window_hours: None,
        sessions_last_5h: 0,
        sessions_last_24h: 0,
        sessions_last_7d: 0,
        messages_last_5h: 0,
        messages_last_24h: 0,
        messages_last_7d: 0,
        tokens_last_5h: 0,
        tokens_last_24h: 0,
        tokens_last_7d: 0,
        weighted_tokens_5h: 0.0,
        weighted_tokens_7d: 0.0,
        last_activity_at: None,
        source_summary: summary.to_string(),
        synced_at: Utc::now().to_rfc3339(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn codex_tail_skips_partial_lines_and_unrelated_limits() {
        let now = Utc::now();
        let record = json!({
            "timestamp":now.to_rfc3339(),
            "payload":{"type":"token_count","rate_limits":{
                "limit_id":"codex","plan_type":"plus",
                "primary":{"used_percent":34.5,"window_minutes":300},
                "secondary":{"used_percent":65,"window_minutes":10080}
            }}
        });
        let mut other = record.clone();
        other["payload"]["rate_limits"]["limit_id"] = json!("other");
        let mut data = vec![b'X'; CODEX_TAIL_BYTES as usize * 2];
        write!(data, "\n{record}\n{other}\n{{\"rate_limits\":").unwrap();
        let len = data.len() as u64;
        let mut reader = std::io::Cursor::new(data);
        let rate = read_codex_tail(&mut reader, len).unwrap().unwrap();
        assert_eq!(rate.primary_pct, Some(34.5));
        assert_eq!(rate.secondary_pct, Some(65.0));
        assert_eq!(rate.primary_window_hours, Some(5.0));
        assert_eq!(rate.secondary_window_hours, Some(168.0));
        assert_eq!(rate.event_time, now);
    }

    #[test]
    fn codex_rechecks_expired_windows_and_rejects_invalid_data() {
        let now = Utc::now();
        let rate = CodexRateSnapshot::parse(
            &json!({
                "primary":{"usedPercent":80,"resetsAt":now.timestamp(),"windowDurationMins":300}
            }),
            now,
        )
        .unwrap();
        assert!(rate.primary_resets_at.is_some_and(|reset| reset <= now));
        assert!(CodexRateSnapshot::parse(&json!({"primary":{"usedPercent":-1}}), now).is_none());
        assert!(CodexRateSnapshot::parse(&json!(null), now).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn automatic_queries_never_start_cli_even_with_stale_or_missing_files() {
        let now = Utc::now();
        let ago = |seconds| Some(now - Duration::seconds(seconds));
        for last in [None, ago(5), ago(90), ago(900), ago(86400), ago(-10)] {
            assert!(!ScanMode::Local.allows_cli(last, now));
        }
        assert!(ScanMode::Manual.allows_cli(None, now));
        assert!(!ScanMode::Manual.allows_cli(ago(4), now));
        assert!(ScanMode::Manual.allows_cli(ago(5), now));
        assert!(query_antigravity_usage_live(ScanMode::Local).is_none());
        assert!(AGY_EXE_CACHE.get().is_none());
    }

    #[cfg(windows)]
    #[test]
    fn background_cli_runs_with_no_console_and_hidden_startup() {
        const MARKER: &str = "GROWTHDOCK_TEST_CONSOLE";
        if std::env::var_os(MARKER).is_some() {
            use windows_sys::Win32::System::Threading::{
                GetStartupInfoW, STARTF_USESHOWWINDOW, STARTUPINFOW,
            };
            #[link(name = "kernel32")]
            extern "system" {
                fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
            }
            let mut pid = 0;
            let mut info: STARTUPINFOW = unsafe { std::mem::zeroed() };
            unsafe {
                GetStartupInfoW(&mut info);
                assert_eq!(GetConsoleProcessList(&mut pid, 1), 0);
            }
            assert_ne!(info.dwFlags & STARTF_USESHOWWINDOW, 0);
            assert_eq!(info.wShowWindow, 0);
            println!("detached-ok");
            return;
        }
        let output = background_cli(&std::env::current_exe().unwrap())
            .args([
                "background_cli_runs_with_no_console_and_hidden_startup",
                "--nocapture",
            ])
            .env(MARKER, "1")
            .stderr(std::process::Stdio::piped())
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("detached-ok"));
    }

    #[test]
    fn gemini_log_reads_only_complete_new_lines_and_expires_old_ones() {
        let now = Utc::now();
        let path = std::env::temp_dir().join(config::new_id());
        let entry = json!({"ts":now.to_rfc3339(), "model":"gemini"}).to_string();
        fs::write(&path, format!("{entry}\n{entry}")).unwrap();
        let mut log = GeminiLog::default();
        log.read(&path, now - Duration::hours(24)).unwrap();
        assert_eq!(log.times.len(), 1);
        let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(f).unwrap();
        drop(f);
        for _ in 0..2 {
            log.read(&path, now - Duration::hours(24)).unwrap();
        }
        assert_eq!(log.times.len(), 2);
        log.read(&path, now + Duration::seconds(1)).unwrap();
        assert!(log.times.is_empty());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn disabled_meter_ignores_data_and_does_not_scan() {
        let mut subs = config::default_subscriptions();
        for sub in &mut subs {
            sub.enabled = false;
        }
        assert!(scan_local_telemetry(&subs, ScanMode::Manual).is_empty());
        let mut tel = empty_telemetry("codex", "");
        tel.detected = true;
        tel.sync_mode = "exact-server".into();
        tel.primary_used_pct = Some(89.);
        assert!(!apply_telemetry_to_subscriptions(&mut subs, &[tel]));
    }

    #[test]
    fn statusline_reads_only_gemini_quota_buckets() {
        let data = json!({"quota":{"gemini-weekly":{"remaining_fraction":0.75},"gemini-5h":{"remaining_fraction":0.5},"claude-5h":{"remaining_fraction":0.1}}});
        let s = parse_agy_status(&data).unwrap();
        assert_eq!(s.five_hour_used_pct, Some(50.));
        assert_eq!(s.weekly_used_pct, Some(25.));
        assert!(
            parse_agy_status(&json!({"quota":{"gemini-5h":{"remaining_fraction":3}}})).is_none()
        );
    }

    #[test]
    fn cli_counts_do_not_replace_antigravity_or_chat_quota() {
        let mut subs = config::default_subscriptions();
        for sub in &mut subs {
            sub.enabled = true;
            sub.primary_window.used = 37.0;
        }
        let mut tel = empty_telemetry("gemini", "");
        tel.detected = true;
        tel.sync_mode = "cli-hook".into();
        tel.messages_last_24h = 2051;
        assert!(apply_telemetry_to_subscriptions(&mut subs, &[tel]));
        for sub in subs {
            assert_eq!(
                sub.primary_window.used,
                if sub.provider == "gemini" {
                    2051.0
                } else {
                    37.0
                }
            );
        }
    }

    #[test]
    fn expired_cycles_keep_the_original_reset_time() {
        let mut window = config::default_subscriptions().remove(0).primary_window;
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 2, 30, 0).unwrap();
        window.next_reset_at = start.to_rfc3339();
        window.cycle_hours = 5.0;
        window.used = 80.0;
        let now = start + Duration::hours(15);
        assert!(advance_window_if_expired(&mut window, now));
        assert_eq!(window.used, 0.0);
        assert_eq!(
            window.next_reset_at,
            (start + Duration::hours(20)).to_rfc3339()
        );
        assert!(!advance_window_if_expired(&mut window, now));
    }

    #[test]
    fn invalid_cycles_do_not_overflow() {
        for hours in [0.0, -1.0, f64::MAX, f64::NAN] {
            assert!(next_cycle_after(Utc::now(), hours, 0).is_none());
        }
    }

    #[test]
    fn disabled_tracking_skips_scans_and_ignores_in_flight_telemetry() {
        let mut subs = config::default_subscriptions();
        for sub in &mut subs {
            sub.auto_track_local = false;
        }
        assert!(scan_local_telemetry(&subs, ScanMode::Manual).is_empty());
        let mut update = empty_telemetry("codex", "");
        update.detected = true;
        update.sync_mode = "exact-server".into();
        update.primary_used_pct = Some(91.0);
        let previous = serde_json::to_value(&subs).unwrap();
        assert!(!apply_telemetry_to_subscriptions(&mut subs, &[update]));
        assert_eq!(serde_json::to_value(&subs).unwrap(), previous);
    }

    #[test]
    fn gemini_removal_preserves_unrelated_commands_in_the_same_group() {
        let unrelated = json!({"name": "other", "description": GEMINI_HOOK_NAME});
        let ours = json!({"name": GEMINI_HOOK_NAME});
        let mut groups = vec![
            json!({"hooks": [ours, unrelated]}),
            json!({"hooks": [ours]}),
        ];
        assert!(remove_gemini_hooks(&mut groups));
        assert_eq!(groups, vec![json!({"hooks": [unrelated]})]);
        assert!(!remove_gemini_hooks(&mut groups));
    }

    #[test]
    fn claude_usage_can_only_drop_in_a_new_cycle() {
        let first = json!({"five_hour": {"used_percentage": 91, "resets_at": 1800000000}});
        let mut next = json!({"five_hour": {"used_percentage": 3, "resets_at": 1800000000}});
        let merge = |new: &serde_json::Value| {
            merge_claude_rate_limits_json(Some(&first), Some(new), 1799999999).unwrap()
        };
        assert_eq!(merge(&next), first);
        next["five_hour"]["resets_at"] = json!(1800018000);
        assert_eq!(merge(&next), next);
    }
}
