use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PowerAction {
    /// Apaga la pantalla (SC_MONITORPOWER = 2)
    DisplayOff,
    /// Suspende la computadora (Sleep)
    Suspend,
    /// Bloquea la sesión de Windows (Win + L)
    Lock,
    /// Solo muestra aviso visual de descanso en el dock
    BreakReminder,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerTimerStatus {
    pub active: bool,
    pub action: Option<PowerAction>,
    pub duration_minutes: u32,
    pub repeat: bool,
    pub trigger_at: Option<String>,
    pub remaining_seconds: u64,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct ActivePowerTimer {
    pub action: PowerAction,
    pub duration_minutes: u32,
    pub repeat: bool,
    pub trigger_at: DateTime<Utc>,
    pub label: String,
}

pub type SharedPowerTimer = Arc<Mutex<Option<ActivePowerTimer>>>;

pub fn status_from_timer(timer: &Option<ActivePowerTimer>) -> PowerTimerStatus {
    match timer {
        Some(t) => {
            let rem = (t.trigger_at - Utc::now()).num_seconds().max(0) as u64;
            PowerTimerStatus {
                active: true,
                action: Some(t.action),
                duration_minutes: t.duration_minutes,
                repeat: t.repeat,
                trigger_at: Some(t.trigger_at.to_rfc3339()),
                remaining_seconds: rem,
                label: t.label.clone(),
            }
        }
        None => PowerTimerStatus::default(),
    }
}

pub fn schedule_timer(
    shared: &SharedPowerTimer,
    action: PowerAction,
    duration_minutes: u32,
    repeat: bool,
    label: Option<String>,
) -> Result<PowerTimerStatus, String> {
    let mins = duration_minutes.clamp(1, 1440);
    let default_label = match action {
        PowerAction::DisplayOff => format!("Apagar pantalla ({mins}m)"),
        PowerAction::Suspend => format!("Suspender PC ({mins}m)"),
        PowerAction::Lock => format!("Bloquear sesión ({mins}m)"),
        PowerAction::BreakReminder => format!("Descanso automático ({mins}m)"),
    };

    let timer = ActivePowerTimer {
        action,
        duration_minutes: mins,
        repeat,
        trigger_at: Utc::now() + Duration::minutes(i64::from(mins)),
        label: label
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default_label),
    };

    let mut guard = shared
        .lock()
        .map_err(|_| "Error programando temporizador de descanso".to_string())?;
    *guard = Some(timer);
    Ok(status_from_timer(&guard))
}

pub fn cancel_timer(shared: &SharedPowerTimer) -> Result<PowerTimerStatus, String> {
    let mut guard = shared
        .lock()
        .map_err(|_| "Error cancelando temporizador".to_string())?;
    *guard = None;
    Ok(PowerTimerStatus::default())
}

#[cfg(windows)]
pub fn turn_off_display() -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageW, HWND_BROADCAST, SC_MONITORPOWER, WM_SYSCOMMAND,
    };

    // Pequeña espera en segundo plano para que el soltar del ratón no despierte el monitor inmediatamente
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(320));
        unsafe {
            SendMessageW(
                HWND_BROADCAST,
                WM_SYSCOMMAND,
                SC_MONITORPOWER as usize,
                2isize,
            );
        }
    });
    Ok(())
}

#[cfg(not(windows))]
pub fn turn_off_display() -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn suspend_system() -> Result<(), String> {
    use windows_sys::Win32::System::Power::SetSuspendState;

    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(250));
        unsafe {
            // bHibernate = 0 (Suspender), bForce = 0, bWakeupEventsDisabled = 0
            SetSuspendState(0, 0, 0);
        }
    });
    Ok(())
}

#[cfg(not(windows))]
pub fn suspend_system() -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn lock_workstation() -> Result<(), String> {
    use windows_sys::Win32::System::Shutdown::LockWorkStation;

    unsafe {
        if LockWorkStation() == 0 {
            return Err("No se pudo bloquear la sesión de Windows".to_string());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn lock_workstation() -> Result<(), String> {
    Ok(())
}

pub fn execute_power_action(app: &AppHandle, action: PowerAction) -> Result<(), String> {
    match action {
        PowerAction::DisplayOff => turn_off_display(),
        PowerAction::Suspend => suspend_system(),
        PowerAction::Lock => lock_workstation(),
        PowerAction::BreakReminder => {
            let _ = app.emit(
                "power-break-triggered",
                "Es momento de tomar un descanso breve para tus ojos y postura.",
            );
            Ok(())
        }
    }
}

/// Hilo en segundo plano que vigila el temporizador de descanso/energía
/// y dispara la acción cuando llega a cero.
pub fn spawn_power_timer_watcher(app: AppHandle, shared: SharedPowerTimer) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(1));

        let mut triggered_action: Option<PowerAction> = None;
        let mut status_to_emit: Option<PowerTimerStatus> = None;

        if let Ok(mut guard) = shared.lock() {
            if let Some(ref mut timer) = *guard {
                let now = Utc::now();
                if now >= timer.trigger_at {
                    triggered_action = Some(timer.action);
                    if timer.repeat {
                        timer.trigger_at =
                            now + Duration::minutes(i64::from(timer.duration_minutes));
                    } else {
                        *guard = None;
                    }
                }
                status_to_emit = Some(status_from_timer(&guard));
            }
        }

        if let Some(status) = status_to_emit {
            let _ = app.emit("power-timer-updated", status);
        }

        if let Some(action) = triggered_action {
            let _ = execute_power_action(&app, action);
        }
    });
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlan {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

fn is_valid_guid(s: &str) -> bool {
    s.len() == 36 && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

#[cfg(windows)]
pub fn list_power_plans() -> Vec<PowerPlan> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let Ok(output) = Command::new("powercfg")
        .arg("/list")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return Vec::new();
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut plans = Vec::new();

    for line in stdout.lines() {
        let trimmed = line.trim();
        // Buscar un GUID estándar de 36 caracteres dentro de la línea
        let guid = trimmed
            .split_whitespace()
            .find(|tok| is_valid_guid(tok))
            .map(|s| s.to_string());

        let Some(guid) = guid else { continue };

        // Extraer el nombre entre paréntesis: `... (Equilibrado) *`
        let name = if let (Some(open), Some(close)) = (trimmed.find('('), trimmed.rfind(')')) {
            if close > open {
                trimmed[open + 1..close].trim().to_string()
            } else {
                guid.clone()
            }
        } else {
            guid.clone()
        };

        let active = trimmed.ends_with('*');
        plans.push(PowerPlan { guid, name, active });
    }

    plans
}

#[cfg(not(windows))]
pub fn list_power_plans() -> Vec<PowerPlan> {
    Vec::new()
}

#[cfg(windows)]
pub fn set_power_plan(guid: &str) -> Result<Vec<PowerPlan>, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let clean = guid.trim();
    if !is_valid_guid(clean) {
        return Err("GUID de plan de energía inválido".to_string());
    }

    let status = Command::new("powercfg")
        .args(["/setactive", clean])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("No se pudo ejecutar powercfg: {e}"))?;

    if !status.success() {
        return Err("Windows rechazó el cambio de plan de energía".to_string());
    }

    Ok(list_power_plans())
}

#[cfg(not(windows))]
pub fn set_power_plan(_guid: &str) -> Result<Vec<PowerPlan>, String> {
    Ok(Vec::new())
}
