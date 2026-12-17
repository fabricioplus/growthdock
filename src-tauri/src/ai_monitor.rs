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
static CODEX_EXE_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
static CLAUDE_EXE_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
static AGY_EXE_CACHE: OnceLock<Option<PathBuf>> = OnceLock::new();
static CODEX_RPC_CACHE: SnapshotCache<CodexRateSnapshot> = OnceLock::new();
static CODEX_RPC_LAST_ATTEMPT: OnceLock<Mutex<Option<DateTime<Utc>>>> = OnceLock::new();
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
pub fn scan_local_telemetry(
    subs: &[AiSubscription],
    force_live_rpc: bool,
) -> Vec<LocalAiTelemetry> {
    let enabled = |provider: &str| {
        subs.iter()
            .any(|s| s.provider == provider && s.auto_track_local)
    };
    let mut results = Vec::new();
    if enabled("codex") {
        results.push(scan_codex_local(force_live_rpc));
    }
    if enabled("claude-code") {
        CLAUDE_CACHE_RECOVERY.get_or_init(rescue_and_cleanup_claude_tmp_files);
        results.push(scan_claude_code_local());
    }
    if enabled("gemini") {
        results.push(scan_gemini_local(force_live_rpc));
    }
    results
}

fn detect_single_cli_version(cmd: &str) -> Option<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        // Solo ejecutar binarios .exe directos (jamás invocar cmd /C ni wrappers .bat/.ps1 que parpadeen terminal)
        let p = Path::new(cmd);
        let is_exe = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false);
        if !is_exe || !p.is_file() {
            return None;
        }

        let output = Command::new(p)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()
            .filter(|o| o.status.success())?;

        let raw = String::from_utf8_lossy(&output.stdout);
        let first = raw
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        if first.is_empty() {
            None
        } else {
            Some(first.chars().take(48).collect())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
        None
    }
}

fn find_exe_via_where(name: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(out) = Command::new("where.exe")
            .arg(name)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                let paths: Vec<PathBuf> = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(PathBuf::from)
                    .filter(|p| p.is_file())
                    .collect();
                // Aceptar EXCLUSIVAMENTE binarios .exe nativos (jamás .cmd/.bat/.ps1 para 0 parpadeos de terminal)
                return paths.into_iter().find(|p| {
                    p.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("exe"))
                        .unwrap_or(false)
                });
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = name;
    }
    None
}

fn find_codex_executable() -> Option<PathBuf> {
    CODEX_EXE_CACHE
        .get_or_init(|| {
            if let Some(local_app) = dirs::data_local_dir() {
                let desktop_cli = local_app
                    .join("Programs")
                    .join("OpenAI")
                    .join("Codex")
                    .join("bin")
                    .join("codex.exe");
                if desktop_cli.is_file() {
                    return Some(desktop_cli);
                }
            }
            if let Some(home) = dirs::home_dir() {
                let local_bin = home.join(".local").join("bin").join("codex.exe");
                if local_bin.is_file() {
                    return Some(local_bin);
                }
            }
            find_exe_via_where("codex")
        })
        .clone()
}

fn find_claude_executable() -> Option<PathBuf> {
    CLAUDE_EXE_CACHE
        .get_or_init(|| {
            if let Some(home) = dirs::home_dir() {
                let local_bin = home.join(".local").join("bin").join("claude.exe");
                if local_bin.is_file() {
                    return Some(local_bin);
                }
            }
            find_exe_via_where("claude")
        })
        .clone()
}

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
            find_exe_via_where("agy")
        })
        .clone()
}

fn cached_cli_version(provider: &str) -> Option<String> {
    static CODEX: OnceLock<Option<String>> = OnceLock::new();
    static CLAUDE: OnceLock<Option<String>> = OnceLock::new();
    static GEMINI: OnceLock<Option<String>> = OnceLock::new();

    let version =
        |exe: Option<PathBuf>| exe.and_then(|p| detect_single_cli_version(&p.to_string_lossy()));
    match provider {
        "codex" => CODEX.get_or_init(|| version(find_codex_executable())),
        "claude-code" => CLAUDE.get_or_init(|| version(find_claude_executable())),
        "gemini" => {
            GEMINI.get_or_init(|| version(find_agy_executable()).map(|v| format!("agy {v}")))
        }
        _ => return None,
    }
    .clone()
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

/// Aplica un preset de plan/suscripción en 1 clic (adaptando automáticamente 1 o 2 ventanas)
pub fn apply_plan_preset(
    subs: &mut [AiSubscription],
    subscription_id: &str,
    preset_id: &str,
) -> Result<bool, String> {
    let sub = subs
        .iter_mut()
        .find(|s| s.id == subscription_id)
        .ok_or_else(|| "Suscripción no encontrada".to_string())?;
    let now = Utc::now();
    let in_5h = (now + Duration::hours(5)).to_rfc3339();
    let in_24h = (now + Duration::hours(24)).to_rfc3339();
    let in_7d = (now + Duration::days(7)).to_rfc3339();

    match preset_id {
        "claude-auto" => {
            sub.auto_track_local = true;
        }
        "claude-pro" => {
            sub.plan_name = "Claude Pro".to_string();
            sub.primary_window.label = "Sesión 5 horas".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.cycle_hours = 5.0;
            if sub.secondary_window.is_none() {
                sub.secondary_window = Some(UsageWindow {
                    label: "Cuota Semanal (7d)".to_string(),
                    used: 0.0,
                    limit: 100.0,
                    unit: "%".to_string(),
                    cycle_hours: 168.0,
                    next_reset_at: in_7d,
                    auto_reset: true,
                    last_reset_at: None,
                });
            }
        }
        "claude-max-5x" => {
            sub.plan_name = "Claude Max 5x".to_string();
            sub.primary_window.label = "Sesión 5 horas".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.cycle_hours = 5.0;
            if sub.secondary_window.is_none() {
                sub.secondary_window = Some(UsageWindow {
                    label: "Cuota Semanal (7d)".to_string(),
                    used: 0.0,
                    limit: 100.0,
                    unit: "%".to_string(),
                    cycle_hours: 168.0,
                    next_reset_at: in_7d,
                    auto_reset: true,
                    last_reset_at: None,
                });
            }
        }
        "claude-ultra-7d" => {
            sub.plan_name = "Claude Max / Ultra (Solo 7d)".to_string();
            sub.primary_window.label = "Cuota Semanal (7d)".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.cycle_hours = 168.0;
            sub.secondary_window = None;
        }
        "codex-auto" => {
            sub.auto_track_local = true;
        }
        "codex-plus" => {
            sub.plan_name = "ChatGPT Plus".to_string();
            sub.primary_window.label = "Ventana 5 horas".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.cycle_hours = 5.0;
            sub.primary_window.next_reset_at = in_5h;
            if sub.secondary_window.is_none() {
                sub.secondary_window = Some(UsageWindow {
                    label: "Límite Semanal (7d)".to_string(),
                    used: 0.0,
                    limit: 100.0,
                    unit: "%".to_string(),
                    cycle_hours: 168.0,
                    next_reset_at: in_7d,
                    auto_reset: true,
                    last_reset_at: None,
                });
            }
        }
        "codex-pro-7d" => {
            sub.plan_name = "ChatGPT Pro / Ultra (Solo 7d)".to_string();
            sub.primary_window.label = "Límite Semanal (7d)".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.cycle_hours = 168.0;
            sub.secondary_window = None;
        }
        "gemini-ultra" => {
            sub.plan_name = "Google AI Ultra".to_string();
            sub.primary_window.label = "Cuota Diaria (24h)".to_string();
            sub.primary_window.unit = "req".to_string();
            sub.primary_window.limit = 2000.0;
            sub.primary_window.cycle_hours = 24.0;
            sub.primary_window.next_reset_at = in_24h;
            sub.secondary_window = None;
            sub.auto_track_local = true;
        }
        "gemini-code-assist" => {
            sub.plan_name = "Gemini Code Assist".to_string();
            sub.primary_window.label = "Cuota Diaria (24h)".to_string();
            sub.primary_window.unit = "req".to_string();
            sub.primary_window.limit = 1000.0;
            sub.primary_window.cycle_hours = 24.0;
            sub.primary_window.next_reset_at = in_24h;
            sub.secondary_window = None;
            sub.auto_track_local = true;
        }
        "gemini-pro" => {
            sub.plan_name = "Google AI Pro".to_string();
            sub.primary_window.label = "Cuota Diaria (24h)".to_string();
            sub.primary_window.unit = "req".to_string();
            sub.primary_window.limit = 500.0;
            sub.primary_window.cycle_hours = 24.0;
            sub.primary_window.next_reset_at = in_24h;
            sub.secondary_window = None;
            sub.auto_track_local = true;
        }
        "gemini-free" => {
            sub.plan_name = "Gemini Free / API".to_string();
            sub.primary_window.label = "Cuota Diaria (24h)".to_string();
            sub.primary_window.unit = "req".to_string();
            sub.primary_window.limit = 250.0;
            sub.primary_window.cycle_hours = 24.0;
            sub.primary_window.next_reset_at = in_24h;
            sub.secondary_window = None;
            sub.auto_track_local = true;
        }
        "gemini-manual-pct" => {
            sub.plan_name = "Google AI (Manual %)".to_string();
            sub.primary_window.label = "Cuota Diaria (24h)".to_string();
            sub.primary_window.unit = "%".to_string();
            sub.primary_window.limit = 100.0;
            sub.primary_window.used = sub.primary_window.used.clamp(0.0, 100.0);
            sub.primary_window.cycle_hours = 24.0;
            sub.secondary_window = None;
            sub.auto_track_local = false;
        }
        other => return Err(format!("Preset de suscripción desconocido: {other}")),
    }

    logger::info(
        "ai",
        format!("Preset aplicado ({subscription_id} -> {preset_id})"),
    );
    Ok(true)
}

/// Abre una terminal ligera con el CLI de la IA seleccionada para revisar `/usage`, `/stats` o iniciar sesión.
pub fn open_provider_terminal(provider: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::process::Command;

        let (title, cmd_line) = match provider {
            "codex" => ("OpenAI Codex CLI", "codex"),
            "claude-code" => ("Claude Code CLI", "claude"),
            "gemini" => ("Google Gemini CLI", "gemini"),
            _ => ("Terminal IA", "powershell"),
        };

        let script = format!(
            "$Host.UI.RawUI.WindowTitle = '{title} · GrowthDock'; Write-Host 'Conectando con {title}...' -ForegroundColor Cyan; {cmd_line}"
        );
        Command::new("powershell.exe")
            .args(["-NoExit", "-NoProfile", "-Command", &script])
            .spawn()
            .map_err(|e| format!("No se pudo abrir la terminal para {provider}: {e}"))?;
        logger::info(
            "ai",
            format!("Terminal abierta para {provider} ({cmd_line})"),
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = provider;
        Ok(())
    }
}

pub fn apply_telemetry_to_subscriptions(
    subs: &mut [AiSubscription],
    telemetry: &[LocalAiTelemetry],
) -> bool {
    let mut changed = process_auto_resets(subs);
    let now = Utc::now();

    for sub in subs.iter_mut() {
        if !sub.auto_track_local {
            continue;
        }
        let Some(tel) = telemetry.iter().find(|t| t.provider == sub.provider) else {
            continue;
        };
        if !tel.detected {
            continue;
        }

        match sub.provider.as_str() {
            "codex" => {
                if let Some(ref plan) = tel.plan_detected {
                    if sub.plan_name != *plan {
                        sub.plan_name = plan.clone();
                        changed = true;
                    }
                }
                if tel.sync_mode == "exact-server" && apply_adaptive_exact_windows(sub, tel, now) {
                    changed = true;
                }
            }

            "claude-code" => {
                if tel.sync_mode == "exact-server" {
                    if apply_adaptive_exact_windows(sub, tel, now) {
                        changed = true;
                    }
                } else if let Some(ref reset_iso) = tel.primary_resets_at {
                    let expired = DateTime::parse_from_rfc3339(&sub.primary_window.next_reset_at)
                        .map(|d| d.with_timezone(&Utc) <= now)
                        .unwrap_or(true);
                    if expired && sub.primary_window.next_reset_at != *reset_iso {
                        sub.primary_window.next_reset_at = reset_iso.clone();
                        changed = true;
                    }
                }
            }

            "gemini" => {
                // Prioridad 1: cuota oficial exacta desde Antigravity CLI (`agy usage --json`)
                if tel.sync_mode == "exact-server" {
                    if let Some(ref plan) = tel.plan_detected {
                        if sub.plan_name != *plan {
                            sub.plan_name = plan.clone();
                            changed = true;
                        }
                    }
                    if apply_adaptive_exact_windows(sub, tel, now) {
                        changed = true;
                    }
                } else {
                    // Respaldo: ventana diaria automática limpia
                    if sub.secondary_window.is_some() {
                        sub.secondary_window = None;
                        changed = true;
                    }
                    if sub.primary_window.label != "Cuota Diaria (24h)" {
                        sub.primary_window.label = "Cuota Diaria (24h)".to_string();
                        changed = true;
                    }
                    if (sub.primary_window.cycle_hours - 24.0).abs() > 0.01 {
                        sub.primary_window.cycle_hours = 24.0;
                        changed = true;
                    }

                    let daily_cap = 1000.0_f64;
                    let target = if sub.primary_window.unit == "%" {
                        ((tel.messages_last_24h as f64 / daily_cap) * 100.0).clamp(0.0, 100.0)
                    } else {
                        (tel.messages_last_24h as f64).min(sub.primary_window.limit.max(1.0))
                    };
                    let rounded = (target * 10.0).round() / 10.0;
                    if (sub.primary_window.used - rounded).abs() > 0.05 {
                        sub.primary_window.used = rounded;
                        changed = true;
                    }

                    if DateTime::parse_from_rfc3339(&sub.primary_window.next_reset_at)
                        .map(|d| d.with_timezone(&Utc) <= now)
                        .unwrap_or(true)
                    {
                        sub.primary_window.next_reset_at = (now + Duration::hours(24)).to_rfc3339();
                        changed = true;
                    }
                }
            }

            _ => {}
        }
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
fn gemini_bridge_script_path() -> PathBuf {
    config::app_data_dir().join(GEMINI_BRIDGE_SCRIPT_NAME)
}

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

    let script_path = gemini_bridge_script_path();
    let out_file = gemini_usage_log_file();
    let out_file_ps = out_file.to_string_lossy().replace('\'', "''");

    // Hook AfterModel oficial de Gemini CLI: registra únicamente marca de tiempo + nombre del modelo
    // (cero prompts, cero credenciales) y devuelve '{}' para no interferir con la terminal.
    let ps_script = format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
[Console]::InputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$raw = [Console]::In.ReadToEnd()
$model = $null
if ($raw) {{
    try {{
        $d = $raw | ConvertFrom-Json
        if ($d.model) {{ $model = [string]$d.model }}
        elseif ($d.llm_request -and $d.llm_request.model) {{ $model = [string]$d.llm_request.model }}
        elseif ($d.model_name) {{ $model = [string]$d.model_name }}
    }} catch {{}}
}}

$outPath = '{out_file_ps}'
$entry = [ordered]@{{
    ts = (Get-Date).ToUniversalTime().ToString('o')
    model = $model
}} | ConvertTo-Json -Compress

try {{
    [System.IO.File]::AppendAllText($outPath, ($entry + "`n"), [System.Text.UTF8Encoding]::new($false))
}} catch {{}}

Write-Output '{{}}'
exit 0
"#
    );

    config::write_atomic(&script_path, &ps_script)?;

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

    let cmd = format!(
        "powershell -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File \"{}\"",
        script_path.to_string_lossy()
    );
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
    Ok(script_path.to_string_lossy().to_string())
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

struct GeminiHookStats {
    reqs_5h: u64,
    reqs_24h: u64,
    reqs_7d: u64,
    latest_model: Option<String>,
    latest_ts: Option<DateTime<Utc>>,
}

fn read_gemini_hook_stats(
    cutoff_5h: DateTime<Utc>,
    cutoff_24h: DateTime<Utc>,
    cutoff_7d: DateTime<Utc>,
) -> Option<GeminiHookStats> {
    let path = gemini_usage_log_file();
    let file = File::open(&path).ok()?;
    let mut reqs_5h = 0u64;
    let mut reqs_24h = 0u64;
    let mut reqs_7d = 0u64;
    let mut latest_model: Option<String> = None;
    let mut latest_ts: Option<DateTime<Utc>> = None;

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let Some(ts) = val.get("ts").and_then(parse_timestamp_value) else {
            continue;
        };
        if ts < cutoff_7d {
            continue;
        }
        reqs_7d += 1;
        if ts >= cutoff_24h {
            reqs_24h += 1;
        }
        if ts >= cutoff_5h {
            reqs_5h += 1;
        }
        if latest_ts.map(|l| ts >= l).unwrap_or(true) {
            latest_ts = Some(ts);
            if let Some(m) = val
                .get("model")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
            {
                latest_model = Some(m.to_string());
            }
        }
    }

    if reqs_7d == 0 {
        return None;
    }

    Some(GeminiHookStats {
        reqs_5h,
        reqs_24h,
        reqs_7d,
        latest_model,
        latest_ts,
    })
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

/// Consulta oficial en vivo a `codex app-server` vía JSON-RPC (`account/rateLimits/read`),
/// controlada por actividad y modo juego:
/// - JAMÁS ejecuta subprocesos durante juegos en pantalla completa (Dota 2, etc.).
/// - En segundo plano solo consulta si hubo actividad real en `~/.codex` (>90s) o pasaron >=15 min con el dock visible.
/// - Registra `last_attempt` para evitar reintentos continuos si falla.
#[cfg(windows)]
fn query_codex_app_server_rate_limits(
    force_live: bool,
    latest_local_activity: Option<DateTime<Utc>>,
) -> Option<CodexRateSnapshot> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let now = Utc::now();
    let cache = CODEX_RPC_CACHE.get_or_init(|| Mutex::new(None));
    let attempt_cell = CODEX_RPC_LAST_ATTEMPT.get_or_init(|| Mutex::new(None));

    let cached_fallback: Option<CodexRateSnapshot> = cache
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(_, s)| s.clone()));
    let last_attempt: Option<DateTime<Utc>> = attempt_cell.lock().ok().and_then(|g| *g);

    if !force_live {
        // Jamás lanzar subprocesos durante juegos / apps en pantalla completa
        if crate::windows_tracker::is_fullscreen_app_active() {
            return cached_fallback;
        }
        if let Some(prev) = last_attempt {
            let elapsed = now - prev;
            let has_new_activity = latest_local_activity.map(|act| act > prev).unwrap_or(false);
            let dock_visible = crate::cursor_passthrough::is_dock_currently_visible();
            // Si hubo uso nuevo en Codex, esperar mínimo 90s; si no hubo uso nuevo, refrescar cada 15 min solo con dock visible
            let should_refresh = if has_new_activity {
                elapsed >= Duration::seconds(90)
            } else {
                dock_visible && elapsed >= Duration::seconds(900)
            };
            if !should_refresh {
                return cached_fallback;
            }
        }
    }

    if let Ok(mut g) = attempt_cell.lock() {
        *g = Some(now);
    }

    let Some(codex_exe) = find_codex_executable() else {
        return cached_fallback;
    };
    let Ok(mut child) = Command::new(&codex_exe)
        .arg("app-server")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    else {
        return cached_fallback;
    };

    // Mantener `stdin_guard` ABIERTO hasta recibir respuesta: cerrarlo envía EOF a `codex app-server`
    // y hace que termine antes de responder `account/rateLimits/read`.
    let mut stdin_guard = child.stdin.take();
    if let Some(ref mut stdin) = stdin_guard {
        let _ = writeln!(
            stdin,
            "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{\"clientInfo\":{{\"name\":\"growthdock\",\"version\":\"0.1.0\"}}}}}}"
        );
        let _ = writeln!(
            stdin,
            "{{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"account/rateLimits/read\",\"params\":{{}}}}"
        );
        let _ = stdin.flush();
    }

    let Some(stdout) = child.stdout.take() else {
        drop(stdin_guard);
        let _ = child.kill();
        let _ = child.wait();
        return cached_fallback;
    };
    let (tx, rx) = mpsc::channel::<CodexRateSnapshot>();

    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if !line.contains("\"rateLimits\"") {
                continue;
            }
            let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            if val.get("id").and_then(|v| v.as_i64()) != Some(2) {
                continue;
            }
            let Some(rl) = val.get("result").and_then(|r| r.get("rateLimits")) else {
                continue;
            };
            let primary = rl.get("primary");
            let secondary = rl.get("secondary");

            let p_pct = primary
                .and_then(|p| p.get("usedPercent").or_else(|| p.get("used_percent")))
                .and_then(|v| v.as_f64());
            let p_reset = primary
                .and_then(|p| p.get("resetsAt").or_else(|| p.get("resets_at")))
                .and_then(parse_timestamp_value);
            let p_hours = primary
                .and_then(|p| {
                    p.get("windowDurationMins")
                        .or_else(|| p.get("window_minutes"))
                })
                .and_then(|v| v.as_f64())
                .map(|m| (m / 60.0).max(0.5));

            let s_pct = secondary
                .and_then(|s| s.get("usedPercent").or_else(|| s.get("used_percent")))
                .and_then(|v| v.as_f64());
            let s_reset = secondary
                .and_then(|s| s.get("resetsAt").or_else(|| s.get("resets_at")))
                .and_then(parse_timestamp_value);
            let s_hours = secondary
                .and_then(|s| {
                    s.get("windowDurationMins")
                        .or_else(|| s.get("window_minutes"))
                })
                .and_then(|v| v.as_f64())
                .map(|m| (m / 60.0).max(1.0));

            let plan_type = rl
                .get("planType")
                .or_else(|| rl.get("plan_type"))
                .and_then(|v| v.as_str())
                .map(format_plan_type);

            if p_pct.is_some() || s_pct.is_some() {
                let _ = tx.send(CodexRateSnapshot {
                    event_time: Utc::now(),
                    primary_pct: p_pct,
                    primary_resets_at: p_reset,
                    primary_window_hours: p_hours,
                    secondary_pct: s_pct,
                    secondary_resets_at: s_reset,
                    secondary_window_hours: s_hours,
                    plan_type,
                });
                break;
            }
        }
    });

    let snap = rx.recv_timeout(std::time::Duration::from_millis(5500)).ok();
    drop(stdin_guard);
    let _ = child.kill();
    let _ = child.wait();

    if let Some(ref s) = snap {
        if let Ok(mut guard) = cache.lock() {
            let changed_val = match &*guard {
                Some((_, prev)) => {
                    prev.primary_pct != s.primary_pct || prev.secondary_pct != s.secondary_pct
                }
                None => true,
            };
            if changed_val {
                logger::info(
                    "ai",
                    format!(
                        "Codex app-server live: primary={:?}%, secondary={:?}%, plan={:?}",
                        s.primary_pct, s.secondary_pct, s.plan_type
                    ),
                );
            }
            *guard = Some((Utc::now(), s.clone()));
        }
        return snap;
    }
    // Si falla transitoriamente (ej. PC despertando de suspensión), conservar el último valor en vivo
    // en vez de retroceder a archivos JSONL antiguos.
    cached_fallback
}

#[cfg(not(windows))]
fn query_codex_app_server_rate_limits(
    _force_live: bool,
    _latest_local_activity: Option<DateTime<Utc>>,
) -> Option<CodexRateSnapshot> {
    None
}

fn scan_codex_local(force_live_rpc: bool) -> LocalAiTelemetry {
    let now = Utc::now();
    let cutoff_5h = now - Duration::hours(5);
    let cutoff_24h = now - Duration::hours(24);
    let cutoff_7d = now - Duration::days(7);

    let Some(home) = dirs::home_dir() else {
        return empty_telemetry("codex", "Carpeta de usuario no disponible");
    };
    let codex_dir = home.join(".codex");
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

    let latest_file_mtime = files.first().map(|(_, t)| *t);

    let mut sessions_5h = 0u32;
    let mut sessions_24h = 0u32;
    let mut sessions_7d = 0u32;
    let mut messages_5h = 0u64;
    let mut messages_24h = 0u64;
    let mut messages_7d = 0u64;
    let mut tokens_5h = 0u64;
    let mut tokens_24h = 0u64;
    let mut tokens_7d = 0u64;
    let mut latest_activity: Option<DateTime<Utc>> = latest_file_mtime;
    // Prioridad 1: consulta en vivo vía `codex app-server` (controlada por actividad y pausada en juegos fullscreen)
    let mut best_rate: Option<CodexRateSnapshot> =
        query_codex_app_server_rate_limits(force_live_rpc, latest_file_mtime);

    let have_live_rpc = best_rate.is_some();

    for (path, mod_time) in files.into_iter().take(25) {
        sessions_7d += 1;
        if mod_time >= cutoff_24h {
            sessions_24h += 1;
        }
        if mod_time >= cutoff_5h {
            sessions_5h += 1;
        }
        if latest_activity.map(|l| mod_time > l).unwrap_or(true) {
            latest_activity = Some(mod_time);
        }

        // Si ya tenemos la cuota oficial en vivo desde `codex app-server`, evitar leer JSONL pesados del disco
        if have_live_rpc {
            continue;
        }

        let Ok(file) = File::open(&path) else {
            continue;
        };
        let reader = BufReader::new(file);
        let mut session_max_tokens = 0u64;
        let mut session_msgs_5h = 0u64;
        let mut session_msgs_24h = 0u64;
        let mut session_msgs_7d = 0u64;

        for line in reader.lines().map_while(Result::ok) {
            if !(line.contains("token_count")
                || line.contains("rate_limits")
                || line.contains("user_message"))
            {
                continue;
            }

            let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            let ts = val
                .get("timestamp")
                .and_then(|v| v.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.with_timezone(&Utc))
                .unwrap_or(mod_time);

            let Some(payload) = val.get("payload") else {
                continue;
            };
            let ptype = payload.get("type").and_then(|v| v.as_str()).unwrap_or("");

            if ptype == "user_message" {
                session_msgs_7d += 1;
                if ts >= cutoff_24h {
                    session_msgs_24h += 1;
                }
                if ts >= cutoff_5h {
                    session_msgs_5h += 1;
                }
            }

            if ptype == "token_count" || payload.get("rate_limits").is_some() {
                if let Some(total) = payload
                    .get("info")
                    .and_then(|i| i.get("total_token_usage"))
                    .and_then(|u| u.get("total_tokens"))
                    .and_then(|v| v.as_u64())
                {
                    if total > session_max_tokens {
                        session_max_tokens = total;
                    }
                }

                if let Some(rl) = payload.get("rate_limits") {
                    let is_newer = best_rate
                        .as_ref()
                        .map(|b| ts >= b.event_time)
                        .unwrap_or(true);
                    if is_newer {
                        let primary = rl.get("primary");
                        let secondary = rl.get("secondary");

                        let p_reset = primary
                            .and_then(|p| p.get("resets_at"))
                            .and_then(|v| v.as_i64())
                            .and_then(unix_secs_to_utc);
                        let p_pct = primary
                            .and_then(|p| p.get("used_percent"))
                            .and_then(|v| v.as_f64());
                        let p_hours = primary
                            .and_then(|p| p.get("window_minutes"))
                            .and_then(|v| v.as_f64())
                            .map(|m| (m / 60.0).max(0.5));

                        let s_reset = secondary
                            .and_then(|s| s.get("resets_at"))
                            .and_then(|v| v.as_i64())
                            .and_then(unix_secs_to_utc);
                        let s_pct = secondary
                            .and_then(|s| s.get("used_percent"))
                            .and_then(|v| v.as_f64());
                        let s_hours = secondary
                            .and_then(|s| s.get("window_minutes"))
                            .and_then(|v| v.as_f64())
                            .map(|m| (m / 60.0).max(1.0));

                        let plan_type = rl
                            .get("plan_type")
                            .and_then(|v| v.as_str())
                            .map(format_plan_type);

                        if p_pct.is_some() || s_pct.is_some() {
                            best_rate = Some(CodexRateSnapshot {
                                event_time: ts,
                                primary_pct: p_pct,
                                primary_resets_at: p_reset,
                                primary_window_hours: p_hours,
                                secondary_pct: s_pct,
                                secondary_resets_at: s_reset,
                                secondary_window_hours: s_hours,
                                plan_type,
                            });
                        }
                    }
                }
            }
        }

        messages_7d += session_msgs_7d;
        messages_24h += session_msgs_24h;
        messages_5h += session_msgs_5h;
        tokens_7d += session_max_tokens;
        if mod_time >= cutoff_24h {
            tokens_24h += session_max_tokens;
        }
        if mod_time >= cutoff_5h {
            tokens_5h += session_max_tokens;
        }
    }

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
                    "Sincronizado directo de ~/.codex/sessions (cuota oficial · {} sesiones en 7d)",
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
                    "Sincronizado directo de ~/.codex/sessions (cuota oficial · {} sesiones en 7d)",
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
        cli_version: cached_cli_version("codex"),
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
        messages_last_5h: messages_5h,
        messages_last_24h: messages_24h,
        messages_last_7d: messages_7d,
        tokens_last_5h: tokens_5h,
        tokens_last_24h: tokens_24h,
        tokens_last_7d: tokens_7d,
        weighted_tokens_5h: tokens_5h as f64,
        weighted_tokens_7d: tokens_7d as f64,
        last_activity_at: latest_activity.map(|d| d.to_rfc3339()),
        source_summary: summary,
        synced_at: now.to_rfc3339(),
    }
}

fn scan_claude_code_local() -> LocalAiTelemetry {
    let now = Utc::now();
    let cutoff_5h = now - Duration::hours(5);
    let cutoff_24h = now - Duration::hours(24);
    let cutoff_7d = now - Duration::days(7);

    let Some(home) = dirs::home_dir() else {
        return empty_telemetry("claude-code", "Carpeta de usuario no disponible");
    };
    let claude_dir = home.join(".claude");
    if !claude_dir.exists() {
        return empty_telemetry("claude-code", "No se detectó ~/.claude en esta PC");
    }

    let mut files = Vec::new();
    collect_recent_files(
        &claude_dir.join("projects"),
        4,
        Some("jsonl"),
        cutoff_7d,
        &mut files,
    );
    files.sort_by_key(|f| std::cmp::Reverse(f.1));

    let mut sessions_5h = 0u32;
    let mut sessions_24h = 0u32;
    let mut sessions_7d = 0u32;
    let messages_5h = 0u64;
    let messages_24h = 0u64;
    let messages_7d = 0u64;
    let tokens_5h = 0u64;
    let tokens_24h = 0u64;
    let tokens_7d = 0u64;
    let weighted_5h = 0.0_f64;
    let weighted_7d = 0.0_f64;
    let mut latest_activity: Option<DateTime<Utc>> = None;
    let latest_model: Option<String> = None;

    // Solo inspeccionar fechas de modificación (cero lectura de archivos .jsonl de cientos de MB cada 30s)
    for (_path, mod_time) in files.into_iter().take(60) {
        sessions_7d += 1;
        if mod_time >= cutoff_24h {
            sessions_24h += 1;
        }
        if mod_time >= cutoff_5h {
            sessions_5h += 1;
        }
        if latest_activity.map(|l| mod_time > l).unwrap_or(true) {
            latest_activity = Some(mod_time);
        }
    }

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
        let act = match (latest_activity, snap.updated_at) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };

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
        cli_version: cached_cli_version("claude-code"),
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
        sessions_last_5h: sessions_5h,
        sessions_last_24h: sessions_24h,
        sessions_last_7d: sessions_7d,
        messages_last_5h: messages_5h,
        messages_last_24h: messages_24h,
        messages_last_7d: messages_7d,
        tokens_last_5h: tokens_5h,
        tokens_last_24h: tokens_24h,
        tokens_last_7d: tokens_7d,
        weighted_tokens_5h: weighted_5h,
        weighted_tokens_7d: weighted_7d,
        last_activity_at: final_activity.map(|d| d.to_rfc3339()),
        source_summary: summary,
        synced_at: now.to_rfc3339(),
    }
}

fn count_gemini_user_turns(path: &Path, max_lines: usize) -> u64 {
    let Ok(file) = File::open(path) else {
        return 0;
    };
    let mut user_turns = 0u64;
    for line in BufReader::new(file)
        .lines()
        .take(max_lines)
        .map_while(Result::ok)
    {
        if line.contains("USER_REQUEST")
            || line.contains("\"role\":\"user\"")
            || line.contains("\"role\": \"user\"")
            || line.contains("\"type\":\"user\"")
            || line.contains("\"type\": \"user\"")
        {
            user_turns += 1;
        }
    }
    user_turns
}

#[derive(Clone)]
struct AgyGeminiSnapshot {
    five_hour_used_pct: Option<f64>,
    five_hour_resets_at: Option<DateTime<Utc>>,
    weekly_used_pct: Option<f64>,
    weekly_resets_at: Option<DateTime<Utc>>,
}

/// Consulta oficial en vivo a Antigravity CLI (`agy.exe usage --json`):
/// controlada por actividad y pausada durante juegos en pantalla completa (0 lag / 0 parpadeos).
#[cfg(windows)]
fn query_antigravity_usage_live(
    force_live: bool,
    latest_local_activity: Option<DateTime<Utc>>,
) -> Option<AgyGeminiSnapshot> {
    use std::io::Read;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let now = Utc::now();
    let cache = AGY_USAGE_CACHE.get_or_init(|| Mutex::new(None));
    let attempt_cell = AGY_USAGE_LAST_ATTEMPT.get_or_init(|| Mutex::new(None));

    let cached_fallback: Option<AgyGeminiSnapshot> = cache
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|(_, s)| s.clone()));
    let last_attempt: Option<DateTime<Utc>> = attempt_cell.lock().ok().and_then(|g| *g);

    if !force_live {
        if crate::windows_tracker::is_fullscreen_app_active() {
            return cached_fallback;
        }
        if let Some(prev) = last_attempt {
            let elapsed = now - prev;
            let has_new_activity = latest_local_activity.map(|act| act > prev).unwrap_or(false);
            let dock_visible = crate::cursor_passthrough::is_dock_currently_visible();
            let should_refresh = if has_new_activity {
                elapsed >= Duration::seconds(90)
            } else {
                dock_visible && elapsed >= Duration::seconds(900)
            };
            if !should_refresh {
                return cached_fallback;
            }
        }
    }

    if let Ok(mut g) = attempt_cell.lock() {
        *g = Some(now);
    }

    let Some(agy_exe) = find_agy_executable() else {
        return cached_fallback;
    };
    let Ok(mut child) = Command::new(&agy_exe)
        .args(["usage", "--json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    else {
        return cached_fallback;
    };

    let Some(mut stdout_pipe) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return cached_fallback;
    };

    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let mut buf = String::new();
        if stdout_pipe.read_to_string(&mut buf).is_ok() {
            let _ = tx.send(buf);
        }
    });

    let stdout = match rx.recv_timeout(std::time::Duration::from_secs(9)) {
        Ok(s) => {
            let _ = child.wait();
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

    let Some(gemini_group) = groups
        .iter()
        .find(|g| {
            g.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.to_ascii_lowercase().contains("gemini"))
                .unwrap_or(false)
        })
        .or_else(|| groups.first())
    else {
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
        let Some(rem_frac) = b.get("remaining_fraction").and_then(|v| v.as_f64()) else {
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
fn query_antigravity_usage_live(
    _force_live: bool,
    _latest_local_activity: Option<DateTime<Utc>>,
) -> Option<AgyGeminiSnapshot> {
    None
}

fn latest_mtime_in_dir(dir: &Path) -> Option<DateTime<Utc>> {
    let mut newest: Option<DateTime<Utc>> = None;
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    for entry in entries.flatten().take(40) {
        if let Ok(meta) = entry.metadata() {
            if let Ok(m) = meta.modified() {
                let dt: DateTime<Utc> = m.into();
                if newest.map(|n| dt > n).unwrap_or(true) {
                    newest = Some(dt);
                }
            }
        }
    }
    newest
}

fn scan_gemini_local(force_live_rpc: bool) -> LocalAiTelemetry {
    let now = Utc::now();
    let cutoff_5h = now - Duration::hours(5);
    let cutoff_24h = now - Duration::hours(24);
    let cutoff_7d = now - Duration::days(7);

    let Some(home) = dirs::home_dir() else {
        return empty_telemetry("gemini", "Carpeta de usuario no disponible");
    };
    let gemini_dir = home.join(".gemini");
    if !gemini_dir.exists() {
        return empty_telemetry("gemini", "No se detectó ~/.gemini en esta PC");
    }

    let latest_agy_mtime = latest_mtime_in_dir(&gemini_dir.join("antigravity").join("brain"));

    // Prioridad 1: cuota oficial exacta vía Antigravity CLI (`agy.exe usage --json`)
    if let Some(agy) = query_antigravity_usage_live(force_live_rpc, latest_agy_mtime) {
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
            provider: "gemini".to_string(),
            detected: true,
            sync_mode: "exact-server".to_string(),
            bridge_installed: is_gemini_bridge_installed(),
            cli_version: cached_cli_version("gemini"),
            detected_windows,
            data_dir: Some(gemini_dir.to_string_lossy().to_string()),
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
            last_activity_at: Some(now.to_rfc3339()),
            source_summary: "Cuota oficial en vivo vía Antigravity CLI (agy usage)".to_string(),
            synced_at: now.to_rfc3339(),
        };
    }

    let mut files = Vec::new();
    collect_recent_files(
        &gemini_dir.join("tmp"),
        4,
        Some("json"),
        cutoff_7d,
        &mut files,
    );
    collect_recent_files(&gemini_dir.join("history"), 3, None, cutoff_7d, &mut files);
    collect_recent_files(
        &gemini_dir.join("antigravity").join("brain"),
        4,
        Some("jsonl"),
        cutoff_7d,
        &mut files,
    );

    let mut sessions_5h = 0u32;
    let mut sessions_24h = 0u32;
    let mut sessions_7d = 0u32;
    let mut messages_5h = 0u64;
    let mut messages_24h = 0u64;
    let mut messages_7d = 0u64;
    let mut latest: Option<DateTime<Utc>> = None;

    files.sort_by_key(|f| std::cmp::Reverse(f.1));
    for (path, mod_time) in files.into_iter().take(60) {
        let is_full_transcript = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.eq_ignore_ascii_case("transcript_full.jsonl"))
            .unwrap_or(false);
        if is_full_transcript {
            continue;
        }

        let turns = if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("jsonl"))
            .unwrap_or(false)
        {
            count_gemini_user_turns(&path, 800).max(1)
        } else {
            1
        };

        sessions_7d += 1;
        messages_7d += turns;
        if latest.map(|l| mod_time > l).unwrap_or(true) {
            latest = Some(mod_time);
        }
        if mod_time >= cutoff_24h {
            sessions_24h += 1;
            messages_24h += turns;
        }
        if mod_time >= cutoff_5h {
            sessions_5h += 1;
            messages_5h += turns;
        }
    }

    let bridge_installed = is_gemini_bridge_installed();
    let hook_stats = read_gemini_hook_stats(cutoff_5h, cutoff_24h, cutoff_7d);

    let (
        sync_mode,
        final_msgs_5h,
        final_msgs_24h,
        final_msgs_7d,
        model_latest,
        final_latest,
        detected_windows,
        summary,
    ) = if let Some(hs) = hook_stats {
        let act = match (latest, hs.latest_ts) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        (
            "cli-hook".to_string(),
            hs.reqs_5h,
            hs.reqs_24h,
            hs.reqs_7d,
            hs.latest_model,
            act,
            vec!["24h".to_string()],
            format!(
                "Hook Gemini CLI activo · {} peticiones reales en 24h ({} en 7d)",
                hs.reqs_24h, hs.reqs_7d
            ),
        )
    } else if bridge_installed {
        (
            "bridge-waiting".to_string(),
            messages_5h,
            messages_24h,
            messages_7d,
            None,
            latest,
            vec!["24h".to_string()],
            "Hook AfterModel activo en ~/.gemini/settings.json · envía 1 prompt en Gemini CLI"
                .to_string(),
        )
    } else {
        (
                "bridge-needed".to_string(),
                messages_5h,
                messages_24h,
                messages_7d,
                None,
                latest,
                vec!["24h".to_string()],
                format!(
                    "Conecta el hook ligero de Gemini CLI o calibra con /stats model ({} sesiones locales en 24h)",
                    sessions_24h
                ),
            )
    };

    LocalAiTelemetry {
        provider: "gemini".to_string(),
        detected: true,
        sync_mode,
        bridge_installed,
        cli_version: cached_cli_version("gemini"),
        detected_windows,
        data_dir: Some(gemini_dir.to_string_lossy().to_string()),
        plan_detected: None,
        model_latest,
        primary_label: Some("Cuota Diaria (24h)".to_string()),
        primary_used_pct: None,
        primary_resets_at: None,
        primary_window_hours: Some(24.0),
        secondary_label: None,
        secondary_used_pct: None,
        secondary_resets_at: None,
        secondary_window_hours: None,
        sessions_last_5h: sessions_5h,
        sessions_last_24h: sessions_24h,
        sessions_last_7d: sessions_7d,
        messages_last_5h: final_msgs_5h,
        messages_last_24h: final_msgs_24h,
        messages_last_7d: final_msgs_7d,
        tokens_last_5h: 0,
        tokens_last_24h: 0,
        tokens_last_7d: 0,
        weighted_tokens_5h: 0.0,
        weighted_tokens_7d: 0.0,
        last_activity_at: final_latest.map(|d| d.to_rfc3339()),
        source_summary: summary,
        synced_at: now.to_rfc3339(),
    }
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
        assert!(scan_local_telemetry(&subs, true).is_empty());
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
