mod ai_monitor;
mod config;
mod cursor_passthrough;
mod desktop;
mod dev_ports;
mod icon_packs;
mod icons;
mod installed_apps;
mod logger;
mod mouse;
mod port_groups;
mod power;
mod shortcuts;
mod system_tray;
mod taskbar;
mod weather;
mod windows_tracker;

use ai_monitor::{AiSyncResult, LocalAiTelemetry};
use chrono::Utc;
use config::{AiSubscription, AppConfig, DockItem, DockItemKind, DockPosition, DockSettings};
use cursor_passthrough::{DockHitRect, PassthroughState, SharedPassthrough};
use dev_ports::DevPortEntry;
use icon_packs::{IconPackSyncReport, LocalIconPackBundle};
use icons::IconCache;
use installed_apps::InstalledApp;
use logger::DiagnosticLogsSnapshot;
use power::{PowerAction, PowerPlan, PowerTimerStatus, SharedPowerTimer};
use std::path::Path;
use std::sync::{Arc, Mutex};
use system_tray::SystemTraySnapshot;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State, WebviewWindow,
    WindowEvent,
};
use weather::WeatherSnapshot;
use windows_tracker::{DiskMetric, RunningWindow, SystemMetrics, WindowTarget};

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub icons: IconCache,
    pub passthrough: SharedPassthrough,
    shortcut: Mutex<Option<shortcuts::Binding>>,
    pub installed_apps_cache: Mutex<Option<Vec<InstalledApp>>>,
    pub power_timer: SharedPowerTimer,
}

#[cfg(windows)]
fn set_window_bounds_atomic(window: &WebviewWindow, x: i32, y: i32, w: u32, h: u32) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = raw_hwnd.0 as HWND;
        unsafe {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                x,
                y,
                w as i32,
                h as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        return;
    }
    let _ = window.set_size(PhysicalSize::new(w, h));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

#[cfg(not(windows))]
fn set_window_bounds_atomic(window: &WebviewWindow, x: i32, y: i32, w: u32, h: u32) {
    let _ = window.set_size(PhysicalSize::new(w, h));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn position_dock_window(window: &WebviewWindow, position: DockPosition, edge_offset_px: u32) {
    let Ok(Some(monitor)) = window.primary_monitor() else {
        return;
    };

    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    let scale = monitor.scale_factor();
    let extra = edge_offset_px.min(160) as f64;

    let (x, y, w, h) = match position {
        DockPosition::Bottom => {
            let h = ((380.0 + extra) * scale).round() as u32;
            let w = mon_size.width;
            (
                mon_pos.x,
                mon_pos.y + (mon_size.height as i32) - (h as i32),
                w,
                h,
            )
        }
        DockPosition::Top => {
            let h = ((380.0 + extra) * scale).round() as u32;
            let w = mon_size.width;
            (mon_pos.x, mon_pos.y, w, h)
        }
        DockPosition::Left => {
            let w = ((380.0 + extra) * scale).round() as u32;
            let h = mon_size.height;
            (mon_pos.x, mon_pos.y, w, h)
        }
        DockPosition::Right => {
            let w = ((380.0 + extra) * scale).round() as u32;
            let h = mon_size.height;
            (
                mon_pos.x + (mon_size.width as i32) - (w as i32),
                mon_pos.y,
                w,
                h,
            )
        }
    };

    set_window_bounds_atomic(window, x, y, w, h);
}

fn position_dock_window_fullscreen(window: &WebviewWindow) {
    let Ok(Some(monitor)) = window.primary_monitor() else {
        return;
    };
    let mon_pos = monitor.position();
    let mon_size = monitor.size();
    set_window_bounds_atomic(
        window,
        mon_pos.x,
        mon_pos.y,
        mon_size.width,
        mon_size.height,
    );
}

fn emit_to_visible_ai_monitor<S: serde::Serialize + Clone>(
    app: &AppHandle,
    event: &str,
    payload: &S,
) {
    if let Some(ai_win) = app.get_webview_window("ai-monitor") {
        if ai_win.is_visible().unwrap_or(false) {
            let _ = ai_win.emit(event, payload.clone());
        }
    }
}

fn emit_subscriptions_update(app: &AppHandle, subs: &[AiSubscription]) {
    if let Some(dock_win) = app.get_webview_window("dock") {
        let _ = dock_win.emit("subscriptions-updated", subs);
    }
    emit_to_visible_ai_monitor(app, "subscriptions-updated", &subs.to_vec());
}

fn show_ai_monitor_window(win: &WebviewWindow) {
    cursor_passthrough::disable_dwm_window_border(win);
    let _ = win.center();
    let _ = win.show();
    let _ = win.set_focus();
    let _ = win.emit("ai-monitor-opened", ());
}

fn hide_ai_monitor_window(win: &WebviewWindow) {
    let _ = win.hide();
    // Estacionar fuera de pantalla cuando está oculta impide que cualquier repintado de WebView2/DWM
    // pueda mostrar un borde o raya blanca en el centro del monitor.
    let _ = win.set_position(PhysicalPosition::new(-32000, -32000));
}

fn broadcast_config_change(app: &AppHandle, cfg: &AppConfig) {
    if let Some(dock_win) = app.get_webview_window("dock") {
        let _ = dock_win.emit("config-updated", cfg);
        let _ = dock_win.emit("subscriptions-updated", &cfg.subscriptions);
    }
    emit_to_visible_ai_monitor(app, "config-updated", cfg);
    emit_to_visible_ai_monitor(app, "subscriptions-updated", &cfg.subscriptions);
}

#[tauri::command]
fn get_app_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a la configuración".to_string())?;
    if ai_monitor::process_auto_resets(&mut cfg.subscriptions) {
        let _ = config::save_config(&cfg);
    }
    Ok(cfg.clone())
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: DockSettings,
) -> Result<AppConfig, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a la configuración".to_string())?;

    let pos_changed = cfg.settings.position != settings.position
        || cfg.settings.edge_offset_px != settings.edge_offset_px;
    let taskbar_changed = cfg.settings.hide_windows_taskbar != settings.hide_windows_taskbar;
    let topmost_changed = cfg.settings.always_on_top != settings.always_on_top;

    // Conservar el atajo anterior si Windows rechaza el nuevo o falla el guardado.
    let mut binding = state
        .shortcut
        .lock()
        .map_err(|_| "Error al cambiar el atajo")?;
    let replacement = if settings.dock_shortcut != cfg.settings.dock_shortcut
        || (!settings.dock_shortcut.is_empty() && binding.is_none())
    {
        Some(shortcuts::Binding::register(&settings.dock_shortcut)?)
    } else {
        None
    };
    let mut updated = cfg.clone();
    updated.settings = settings.clone();
    config::save_config(&updated)?;
    if let Some(next) = replacement {
        *binding = next;
    }
    drop(binding);
    *cfg = updated;
    windows_tracker::set_gpu_sampler_enabled(settings.show_gpu_docklet);

    let is_modal_open = if let Ok(mut pt) = state.passthrough.lock() {
        pt.auto_hide = settings.auto_hide;
        pt.mouse_button = settings.dock_mouse_button;
        pt.auto_hide_delay_ms = settings.auto_hide_delay_ms;
        pt.always_on_top = settings.always_on_top;
        pt.position = settings.position;
        pt.modal_open
    } else {
        false
    };

    if let Some(dock_win) = app.get_webview_window("dock") {
        if pos_changed && !is_modal_open {
            position_dock_window(&dock_win, settings.position, settings.edge_offset_px);
        }
        if topmost_changed {
            cursor_passthrough::apply_window_topmost(&dock_win, settings.always_on_top);
        }
    }

    if taskbar_changed {
        let _ = taskbar::set_taskbar_hidden(settings.hide_windows_taskbar);
    }

    if let Some(ai_win) = app.get_webview_window("ai-monitor") {
        let _ = ai_win.set_always_on_top(settings.ai_panel_pinned);
    }

    let cloned = cfg.clone();
    drop(cfg);
    broadcast_config_change(&app, &cloned);
    Ok(cloned)
}

#[tauri::command]
fn save_dock_items(
    app: AppHandle,
    state: State<'_, AppState>,
    items: Vec<DockItem>,
) -> Result<AppConfig, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a la configuración".to_string())?;
    let mut updated = cfg.clone();
    updated.items = items;
    config::save_config(&updated)?;
    *cfg = updated;
    let cloned = cfg.clone();
    drop(cfg);
    broadcast_config_change(&app, &cloned);
    Ok(cloned)
}

#[tauri::command]
fn add_dropped_paths(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<AppConfig, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a la configuración".to_string())?;

    let mut updated = cfg.clone();
    for raw in paths {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let path = Path::new(trimmed);
        let name = path
            .file_stem()
            .or_else(|| path.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Aplicación".to_string());

        let is_lnk = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false);

        let mut final_target = trimmed.to_string();
        let mut final_args = None;
        if is_lnk {
            if let Some(lnk) = icons::resolve_lnk(path) {
                if let Some(t) = lnk.target_path {
                    if Path::new(&t).exists() {
                        final_target = t;
                        final_args = lnk.args;
                    }
                }
            }
        }

        let final_path = Path::new(&final_target);
        let kind = if final_path.is_dir() {
            DockItemKind::Folder
        } else {
            DockItemKind::App
        };

        updated.items.push(DockItem {
            id: config::new_id(),
            name,
            target: final_target,
            args: final_args,
            icon: None,
            kind,
        });
    }

    config::save_config(&updated)?;
    *cfg = updated.clone();
    drop(cfg);
    broadcast_config_change(&app, &updated);
    Ok(updated)
}

#[tauri::command]
fn launch_dock_item(target: String, args: Option<String>) -> Result<(), String> {
    windows_tracker::launch_target(&target, args.as_deref())
}

#[tauri::command]
async fn pick_path_dialog(mode: String) -> Result<Option<String>, String> {
    let is_folder = mode.eq_ignore_ascii_case("folder");
    let picked = tauri::async_runtime::spawn_blocking(move || {
        if is_folder {
            rfd::FileDialog::new()
                .set_title("Seleccionar carpeta para GrowthDock")
                .pick_folder()
        } else {
            rfd::FileDialog::new()
                .set_title("Seleccionar aplicación o archivo para GrowthDock")
                .add_filter(
                    "Aplicaciones y accesos",
                    &["exe", "lnk", "bat", "cmd", "msc"],
                )
                .add_filter("Todos los archivos", &["*"])
                .pick_file()
        }
    })
    .await
    .map_err(|e| format!("Error abriendo el selector nativo: {e}"))?;

    Ok(picked.map(|p| p.to_string_lossy().to_string()))
}

#[tauri::command]
fn extract_icon(state: State<'_, AppState>, path: String, hwnd: Option<isize>) -> Option<String> {
    state.icons.get_icon_data_url_with_hwnd(&path, hwnd)
}

#[tauri::command]
fn invalidate_icon_cache(state: State<'_, AppState>, path: Option<String>) {
    state.icons.invalidate(path.as_deref());
}

#[tauri::command]
fn list_installed_apps(state: State<'_, AppState>, refresh: Option<bool>) -> Vec<InstalledApp> {
    let force = refresh.unwrap_or(false);
    if !force {
        if let Ok(guard) = state.installed_apps_cache.lock() {
            if let Some(cached) = guard.as_ref() {
                return cached.clone();
            }
        }
    }

    let scanned = installed_apps::scan_installed_apps();
    if let Ok(mut guard) = state.installed_apps_cache.lock() {
        *guard = Some(scanned.clone());
    }
    scanned
}

#[tauri::command]
fn get_running_windows() -> Vec<RunningWindow> {
    windows_tracker::list_running_windows()
}

#[tauri::command]
async fn focus_window(windows: Vec<WindowTarget>, toggle: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || windows_tracker::focus_window(windows, toggle))
        .await
        .map_err(|e| format!("No se pudo cambiar de ventana: {e}"))?
}

#[tauri::command]
fn close_window(hwnd: isize) -> Result<(), String> {
    windows_tracker::close_window(hwnd)
}

#[tauri::command]
fn get_system_metrics() -> SystemMetrics {
    windows_tracker::get_system_metrics()
}

#[tauri::command]
fn list_available_disks() -> Vec<DiskMetric> {
    windows_tracker::list_all_disks()
}

#[tauri::command]
fn set_taskbar_hidden(
    app: AppHandle,
    state: State<'_, AppState>,
    hide: bool,
) -> Result<bool, String> {
    let hidden = taskbar::set_taskbar_hidden(hide)?;
    if let Ok(mut cfg) = state.config.lock() {
        cfg.settings.hide_windows_taskbar = hidden;
        let _ = config::save_config(&cfg);
        let cloned = cfg.clone();
        drop(cfg);
        broadcast_config_change(&app, &cloned);
    }
    Ok(hidden)
}

#[tauri::command]
async fn desktop_icons(hidden: Option<bool>) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || desktop::icons_hidden(hidden))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_taskbar_hidden() -> bool {
    taskbar::is_taskbar_hidden()
}

#[tauri::command]
fn set_mouse_capture(
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: u32,
    enabled: bool,
) -> Result<(), String> {
    let mut pt = state
        .passthrough
        .lock()
        .map_err(|_| "No se pudo acceder al dock.")?;
    if window.label() != "dock" || (enabled && !pt.modal_open) {
        return Err("Abre Ajustes para detectar el botón.".into());
    }
    if enabled {
        pt.mouse_capture = Some(mouse::Capture::new(id));
    } else if pt.mouse_capture.is_some_and(|capture| capture.id == id) {
        pt.mouse_capture = None;
    }
    Ok(())
}

#[tauri::command]
fn update_hit_rect(
    state: State<'_, AppState>,
    rect: DockHitRect,
    popover_rect: Option<DockHitRect>,
    modal_open: bool,
) -> Result<(), String> {
    let mut pt = state
        .passthrough
        .lock()
        .map_err(|_| "Error actualizando zona interactiva".to_string())?;
    pt.rect = rect;
    pt.popover_rect = popover_rect;
    pt.modal_open = modal_open;
    Ok(())
}

#[tauri::command]
fn set_modal_overlay_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    active: bool,
) -> Result<(), String> {
    if let Ok(mut pt) = state.passthrough.lock() {
        pt.modal_open = active;
        if !active {
            pt.mouse_capture = None;
        }
    }

    let (pos, offset, always_on_top) = state
        .config
        .lock()
        .map(|c| {
            (
                c.settings.position,
                c.settings.edge_offset_px,
                c.settings.always_on_top,
            )
        })
        .unwrap_or((DockPosition::Bottom, 12, true));

    if let Some(dock_win) = app.get_webview_window("dock") {
        if active {
            position_dock_window_fullscreen(&dock_win);
            let _ = dock_win.set_ignore_cursor_events(false);
            cursor_passthrough::apply_window_topmost(&dock_win, true);
            let _ = dock_win.set_focus();
        } else {
            position_dock_window(&dock_win, pos, offset);
            cursor_passthrough::disable_dwm_window_border(&dock_win);
            cursor_passthrough::apply_window_topmost(&dock_win, always_on_top);
        }
    }
    Ok(())
}

#[tauri::command]
fn toggle_ai_monitor(app: AppHandle) -> Result<bool, String> {
    let Some(win) = app.get_webview_window("ai-monitor") else {
        return Err("Ventana de Monitor IA no encontrada".to_string());
    };
    let visible = win.is_visible().unwrap_or(false);
    if visible {
        hide_ai_monitor_window(&win);
        Ok(false)
    } else {
        show_ai_monitor_window(&win);
        Ok(true)
    }
}

#[tauri::command]
fn hide_ai_monitor(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("ai-monitor") {
        hide_ai_monitor_window(&win);
    }
    Ok(())
}

#[tauri::command]
fn set_ai_monitor_pinned(
    app: AppHandle,
    state: State<'_, AppState>,
    pinned: bool,
) -> Result<bool, String> {
    if let Some(win) = app.get_webview_window("ai-monitor") {
        let _ = win.set_always_on_top(pinned);
    }
    if let Ok(mut cfg) = state.config.lock() {
        cfg.settings.ai_panel_pinned = pinned;
        let _ = config::save_config(&cfg);
        let cloned = cfg.clone();
        drop(cfg);
        broadcast_config_change(&app, &cloned);
    }
    Ok(pinned)
}

#[tauri::command]
fn get_subscriptions(state: State<'_, AppState>) -> Result<Vec<AiSubscription>, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a suscripciones".to_string())?;
    if ai_monitor::process_auto_resets(&mut cfg.subscriptions) {
        let _ = config::save_config(&cfg);
    }
    Ok(cfg.subscriptions.clone())
}

#[tauri::command]
fn save_subscriptions(
    app: AppHandle,
    state: State<'_, AppState>,
    mut subscriptions: Vec<AiSubscription>,
) -> Result<Vec<AiSubscription>, String> {
    ai_monitor::process_auto_resets(&mut subscriptions);
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error guardando suscripciones".to_string())?;
    cfg.subscriptions = subscriptions;
    config::save_config(&cfg)?;
    let cloned = cfg.clone();
    drop(cfg);
    broadcast_config_change(&app, &cloned);
    Ok(cloned.subscriptions)
}

#[tauri::command]
fn adjust_subscription_usage(
    app: AppHandle,
    state: State<'_, AppState>,
    subscription_id: String,
    window_slot: String,
    delta: Option<f64>,
    exact_value: Option<f64>,
) -> Result<Vec<AiSubscription>, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error actualizando uso".to_string())?;

    let sub = cfg
        .subscriptions
        .iter_mut()
        .find(|s| s.id == subscription_id)
        .ok_or_else(|| "Suscripción no encontrada".to_string())?;

    let target_win = match window_slot.as_str() {
        "secondary" => sub
            .secondary_window
            .as_mut()
            .ok_or_else(|| "Esta suscripción no tiene ventana secundaria".to_string())?,
        _ => &mut sub.primary_window,
    };

    if let Some(val) = exact_value {
        target_win.used = val.clamp(0.0, target_win.limit.max(1.0));
    } else if let Some(d) = delta {
        target_win.used = (target_win.used + d).clamp(0.0, target_win.limit.max(1.0));
    }

    config::save_config(&cfg)?;
    let cloned = cfg.clone();
    drop(cfg);
    broadcast_config_change(&app, &cloned);
    Ok(cloned.subscriptions)
}

#[tauri::command]
fn reset_subscription_window(
    app: AppHandle,
    state: State<'_, AppState>,
    subscription_id: String,
    window_slot: String,
) -> Result<Vec<AiSubscription>, String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error reiniciando ventana".to_string())?;

    let sub = cfg
        .subscriptions
        .iter_mut()
        .find(|s| s.id == subscription_id)
        .ok_or_else(|| "Suscripción no encontrada".to_string())?;

    let target_win = match window_slot.as_str() {
        "secondary" => sub
            .secondary_window
            .as_mut()
            .ok_or_else(|| "Esta suscripción no tiene ventana secundaria".to_string())?,
        _ => &mut sub.primary_window,
    };

    let now = Utc::now();
    let next = ai_monitor::next_cycle_after(now, target_win.cycle_hours, 0)
        .ok_or("Duración de ciclo inválida")?;
    target_win.used = 0.0;
    target_win.last_reset_at = Some(now.to_rfc3339());
    target_win.next_reset_at = next.to_rfc3339();

    config::save_config(&cfg)?;
    let cloned = cfg.clone();
    drop(cfg);
    broadcast_config_change(&app, &cloned);
    Ok(cloned.subscriptions)
}

#[tauri::command]
async fn scan_local_ai_telemetry(
    state: State<'_, AppState>,
) -> Result<Vec<LocalAiTelemetry>, String> {
    scan_enabled_providers(&state, false).await
}

fn subscription_snapshot(state: &AppState) -> Result<Vec<AiSubscription>, String> {
    state
        .config
        .lock()
        .map(|cfg| cfg.subscriptions.clone())
        .map_err(|_| "Error accediendo a suscripciones".to_string())
}

async fn scan_enabled_providers(
    state: &AppState,
    force: bool,
) -> Result<Vec<LocalAiTelemetry>, String> {
    let subs = subscription_snapshot(state)?;
    // El acceso al disco y los CLI no debe bloquear la interfaz ni el mutex de configuración.
    tauri::async_runtime::spawn_blocking(move || ai_monitor::scan_local_telemetry(&subs, force))
        .await
        .map_err(|e| format!("Error consultando las suscripciones: {e}"))
}

async fn refresh_subscriptions(
    app: AppHandle,
    state: State<'_, AppState>,
    force: bool,
) -> Result<AiSyncResult, String> {
    let telemetry = scan_enabled_providers(&state, force).await?;
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error sincronizando suscripciones IA".to_string())?;
    let mut updated = cfg.clone();
    if ai_monitor::apply_telemetry_to_subscriptions(&mut updated.subscriptions, &telemetry) {
        config::save_config(&updated)?;
        *cfg = updated;
    }
    let subscriptions = cfg.subscriptions.clone();
    drop(cfg);
    emit_subscriptions_update(&app, &subscriptions);
    emit_to_visible_ai_monitor(&app, "telemetry-updated", &telemetry);
    Ok(AiSyncResult {
        subscriptions,
        telemetry,
    })
}

#[tauri::command]
async fn sync_ai_now(app: AppHandle, state: State<'_, AppState>) -> Result<AiSyncResult, String> {
    refresh_subscriptions(app, state, true).await
}

fn edit_subscriptions(
    app: &AppHandle,
    state: &AppState,
    change: impl FnOnce(&mut [AiSubscription]) -> Result<(), String>,
) -> Result<(), String> {
    let mut cfg = state
        .config
        .lock()
        .map_err(|_| "Error accediendo a suscripciones".to_string())?;
    let mut updated = cfg.clone();
    change(&mut updated.subscriptions)?;
    config::save_config(&updated)?;
    *cfg = updated.clone();
    drop(cfg);
    broadcast_config_change(app, &updated);
    Ok(())
}

#[tauri::command]
async fn toggle_ai_auto_sync(
    app: AppHandle,
    state: State<'_, AppState>,
    subscription_id: String,
    enabled: bool,
) -> Result<AiSyncResult, String> {
    edit_subscriptions(&app, &state, |subs| {
        let sub = subs
            .iter_mut()
            .find(|s| s.id == subscription_id)
            .ok_or("Suscripción no encontrada")?;
        sub.auto_track_local = enabled;
        Ok(())
    })?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
async fn install_claude_bridge(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AiSyncResult, String> {
    ai_monitor::install_claude_statusline_bridge()?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
async fn uninstall_claude_bridge(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AiSyncResult, String> {
    ai_monitor::uninstall_claude_statusline_bridge()?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
async fn install_gemini_bridge(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AiSyncResult, String> {
    ai_monitor::install_gemini_cli_bridge()?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
async fn uninstall_gemini_bridge(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AiSyncResult, String> {
    ai_monitor::uninstall_gemini_cli_bridge()?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
async fn apply_ai_plan_preset(
    app: AppHandle,
    state: State<'_, AppState>,
    subscription_id: String,
    preset_id: String,
) -> Result<AiSyncResult, String> {
    edit_subscriptions(&app, &state, |subs| {
        ai_monitor::apply_plan_preset(subs, &subscription_id, &preset_id)?;
        Ok(())
    })?;
    refresh_subscriptions(app, state, false).await
}

#[tauri::command]
fn open_ai_terminal(provider: String) -> Result<(), String> {
    ai_monitor::open_provider_terminal(&provider)
}

#[tauri::command]
fn run_power_action(app: AppHandle, action: PowerAction) -> Result<(), String> {
    power::execute_power_action(&app, action)
}

#[tauri::command]
fn schedule_power_timer(
    app: AppHandle,
    state: State<'_, AppState>,
    action: PowerAction,
    duration_minutes: u32,
    repeat: bool,
    label: Option<String>,
) -> Result<PowerTimerStatus, String> {
    let status =
        power::schedule_timer(&state.power_timer, action, duration_minutes, repeat, label)?;
    let _ = app.emit("power-timer-updated", &status);
    Ok(status)
}

#[tauri::command]
fn cancel_power_timer(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<PowerTimerStatus, String> {
    let status = power::cancel_timer(&state.power_timer)?;
    let _ = app.emit("power-timer-updated", &status);
    Ok(status)
}

#[tauri::command]
fn get_power_timer_status(state: State<'_, AppState>) -> PowerTimerStatus {
    state
        .power_timer
        .lock()
        .map(|g| power::status_from_timer(&g))
        .unwrap_or_default()
}

#[tauri::command]
fn list_power_plans() -> Vec<PowerPlan> {
    power::list_power_plans()
}

#[tauri::command]
fn set_power_plan(guid: String) -> Result<Vec<PowerPlan>, String> {
    power::set_power_plan(&guid)
}

#[tauri::command]
async fn get_weather(
    state: State<'_, AppState>,
    location: Option<String>,
    unit: Option<String>,
    meteum_api_key: Option<String>,
    force: Option<bool>,
) -> Result<WeatherSnapshot, String> {
    let (cfg_loc, cfg_unit, cfg_key) = state
        .config
        .lock()
        .map(|c| {
            (
                c.settings.weather_location.clone(),
                c.settings.weather_unit.clone(),
                c.settings.meteum_api_key.clone(),
            )
        })
        .unwrap_or_else(|_| (String::new(), "C".to_string(), String::new()));

    let q = location.unwrap_or(cfg_loc);
    let u = unit.unwrap_or(cfg_unit);
    let k = meteum_api_key.unwrap_or(cfg_key);
    let f = force.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || weather::get_weather(&q, &u, &k, f))
        .await
        .map_err(|e| format!("Error consultando el clima: {e}"))?
}

#[tauri::command]
async fn list_dev_ports(
    include_all: Option<bool>,
    details: Option<bool>,
) -> Result<Vec<DevPortEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        dev_ports::list_listening_ports(include_all.unwrap_or(false), details.unwrap_or(false))
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn stop_port_group(
    window: WebviewWindow,
    endpoints: Vec<port_groups::Endpoint>,
) -> Result<usize, String> {
    if window.label() != "dock" {
        return Err("Acción no disponible".into());
    }
    tauri::async_runtime::spawn_blocking(move || port_groups::stop(endpoints))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn kill_dev_port(pid: u32) -> Result<(), String> {
    dev_ports::kill_port_process(pid)
}

#[tauri::command]
fn list_system_tray_items() -> SystemTraySnapshot {
    system_tray::list_system_tray_snapshot()
}

#[tauri::command]
fn activate_tray_app(pid: u32, exe_path: String) -> Result<(), String> {
    system_tray::activate_tray_app(pid, &exe_path)
}

#[tauri::command]
async fn interact_tray_app(
    name: String,
    tooltip: String,
    exe_name: String,
    pid: u32,
    exe_path: String,
    right_click: bool,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        system_tray::interact_tray_app_native(
            &name,
            &tooltip,
            &exe_name,
            pid,
            &exe_path,
            right_click,
        )
    })
    .await
    .map_err(|e| format!("Error interactuando con bandeja del sistema: {e}"))?
}

#[tauri::command]
async fn run_system_tray_action(action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || system_tray::run_system_tray_action(&action))
        .await
        .map_err(|e| format!("Error ejecutando acción de bandeja: {e}"))?
}

#[tauri::command]
fn set_diagnostics_enabled(enabled: bool) -> Result<DiagnosticLogsSnapshot, String> {
    logger::set_enabled(enabled)?;
    Ok(get_diagnostic_logs())
}

#[tauri::command]
fn report_ui_error(window: WebviewWindow, line: u32, promise: bool) {
    if logger::enabled() {
        let source = if window.label() == "ai-monitor" {
            "monitor"
        } else {
            "dock"
        };
        logger::error(
            "diagnostic",
            format!("Error de interfaz, vista={source}, línea={line}, promesa={promise}"),
        );
    }
}

#[tauri::command]
fn get_diagnostic_logs() -> DiagnosticLogsSnapshot {
    DiagnosticLogsSnapshot {
        enabled: logger::enabled(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        log_path: logger::log_file_path().to_string_lossy().to_string(),
        taskbar_summary: taskbar::diagnostic_summary(),
        entries: logger::get_entries(),
    }
}

#[tauri::command]
fn clear_diagnostic_logs() -> Result<DiagnosticLogsSnapshot, String> {
    logger::clear_logs()?;
    Ok(get_diagnostic_logs())
}

#[tauri::command]
fn open_logs_folder() -> Result<(), String> {
    let dir = config::app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    windows_tracker::launch_target(&dir.to_string_lossy(), None)
}

#[tauri::command]
fn get_local_icon_pack_bundle() -> LocalIconPackBundle {
    icon_packs::get_local_icon_pack_bundle()
}

#[tauri::command]
async fn sync_local_icon_pack(
    state: State<'_, AppState>,
    force: Option<bool>,
) -> Result<IconPackSyncReport, String> {
    let pinned_items = state
        .config
        .lock()
        .map(|c| c.items.clone())
        .unwrap_or_default();
    let force_redownload = force.unwrap_or(false);

    let report = match tauri::async_runtime::spawn_blocking(move || {
        icon_packs::sync_local_icon_pack(pinned_items, force_redownload)
    })
    .await
    {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            logger::warn("icons", format!("Error sincronizando iconos locales: {e}"));
            return Err(e);
        }
        Err(e) => {
            let msg = format!("Error sincronizando iconos locales: {e}");
            logger::warn("icons", &msg);
            return Err(msg);
        }
    };

    // Invalidar caché de apps instaladas para que el selector también refleje programas nuevos
    if let Ok(mut guard) = state.installed_apps_cache.lock() {
        *guard = None;
    }

    Ok(report)
}

#[tauri::command]
async fn cache_single_dashboard_icon(slug: String) -> Result<LocalIconPackBundle, String> {
    tauri::async_runtime::spawn_blocking(move || icon_packs::cache_single_dashboard_icon(&slug))
        .await
        .map_err(|e| format!("Error descargando icono de Dashboard Icons: {e}"))?
}

#[tauri::command]
fn open_icon_packs_folder() -> Result<(), String> {
    let dir = icon_packs::icon_packs_dir();
    let _ = std::fs::create_dir_all(&dir);
    windows_tracker::launch_target(&dir.to_string_lossy(), None)
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    logger::info("app", "Cerrando GrowthDock por solicitud del usuario");
    taskbar::restore_taskbar_if_hidden();
    app.exit(0);
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle_dock = MenuItem::with_id(
        app,
        "toggle-dock",
        "Mostrar / Ocultar Dock",
        true,
        None::<&str>,
    )?;
    let open_ai = MenuItem::with_id(
        app,
        "open-ai",
        "Abrir Monitor de Uso IA (Codex · Claude · Gemini)",
        true,
        None::<&str>,
    )?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let screen_off = MenuItem::with_id(
        app,
        "screen-off",
        "Apagar pantalla ahora",
        true,
        None::<&str>,
    )?;
    let suspend_pc = MenuItem::with_id(app, "suspend-pc", "Suspender equipo", true, None::<&str>)?;
    let sep_pwr = PredefinedMenuItem::separator(app)?;
    let toggle_tb = MenuItem::with_id(
        app,
        "toggle-taskbar",
        "Ocultar / Mostrar barra de Windows",
        true,
        None::<&str>,
    )?;
    let restore_tb = MenuItem::with_id(
        app,
        "restore-taskbar",
        "Restaurar barra de Windows (Emergencia)",
        true,
        None::<&str>,
    )?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Salir de GrowthDock", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &toggle_dock,
            &open_ai,
            &sep1,
            &screen_off,
            &suspend_pc,
            &sep_pwr,
            &toggle_tb,
            &restore_tb,
            &sep2,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("growthdock-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("GrowthDock · Dock & Monitor de Suscripciones IA")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle-dock" => {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(mut pt) = state.passthrough.lock() {
                        if pt.dock_revealed && !pt.manually_hidden && !pt.modal_open {
                            pt.manually_hidden = true;
                        } else {
                            pt.manually_hidden = false;
                            shortcuts::request_reveal();
                        }
                    }
                }
            }
            "open-ai" => {
                if let Some(win) = app.get_webview_window("ai-monitor") {
                    show_ai_monitor_window(&win);
                }
            }
            "screen-off" => {
                let _ = power::turn_off_display();
            }
            "suspend-pc" => {
                let _ = power::suspend_system();
            }
            "toggle-taskbar" => {
                let next = !taskbar::is_taskbar_hidden();
                let _ = taskbar::set_taskbar_hidden(next);
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(mut cfg) = state.config.lock() {
                        cfg.settings.hide_windows_taskbar = next;
                        let _ = config::save_config(&cfg);
                        let cloned = cfg.clone();
                        drop(cfg);
                        broadcast_config_change(app, &cloned);
                    }
                }
            }
            "restore-taskbar" => {
                let _ = taskbar::set_taskbar_hidden(false);
                if let Some(state) = app.try_state::<AppState>() {
                    if let Ok(mut cfg) = state.config.lock() {
                        cfg.settings.hide_windows_taskbar = false;
                        let _ = config::save_config(&cfg);
                        let cloned = cfg.clone();
                        drop(cfg);
                        broadcast_config_change(app, &cloned);
                    }
                }
            }
            "quit" => {
                taskbar::restore_taskbar_if_hidden();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("ai-monitor") {
                    let visible = win.is_visible().unwrap_or(false);
                    if visible {
                        hide_ai_monitor_window(&win);
                    } else {
                        show_ai_monitor_window(&win);
                    }
                }
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let _tray = builder.build(app)?;
    Ok(())
}

fn spawn_auto_reset_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        // Primer escaneo suave tras 3s para no bloquear el arranque del dock
        std::thread::sleep(std::time::Duration::from_secs(3));
        let mut tick: u32 = 2; // el primer tick (3) hace la sincronización inicial si no hay juego fullscreen
        loop {
            tick = tick.wrapping_add(1);
            let Some(state) = app.try_state::<AppState>() else {
                std::thread::sleep(std::time::Duration::from_secs(10));
                continue;
            };

            // MODO JUEGO / PANTALLA COMPLETA: JAMÁS escanear disco ni lanzar CLIs en segundo plano
            // (0 micro-cortes, 0 parpadeos de terminal, 0 robos de foco en Dota 2 o cualquier juego).
            let in_fullscreen = windows_tracker::is_fullscreen_app_active();

            // Cada 30s revisar archivos locales ligeros (y RPC solo si hubo actividad nueva o pasaron >=15 min)
            let do_full_sync = !in_fullscreen && tick.is_multiple_of(3);
            let scanned_tel = if do_full_sync {
                subscription_snapshot(&state)
                    .ok()
                    .map(|subs| ai_monitor::scan_local_telemetry(&subs, false))
            } else {
                None
            };

            let updated_subs = if let Ok(mut cfg) = state.config.lock() {
                if let Some(ref tel) = scanned_tel {
                    if ai_monitor::apply_telemetry_to_subscriptions(&mut cfg.subscriptions, tel) {
                        let _ = config::save_config(&cfg);
                        Some(cfg.subscriptions.clone())
                    } else {
                        None
                    }
                } else if ai_monitor::process_auto_resets(&mut cfg.subscriptions) {
                    let _ = config::save_config(&cfg);
                    Some(cfg.subscriptions.clone())
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(subs) = updated_subs {
                emit_subscriptions_update(&app, &subs);
            }
            if let Some(tel) = scanned_tel {
                // Jamás despertar ni repintar la ventana oculta `ai-monitor` cuando está escondida
                emit_to_visible_ai_monitor(&app, "telemetry-updated", &tel);
            }

            std::thread::sleep(std::time::Duration::from_secs(10));
        }
    });
}

#[cfg(windows)]
fn acquire_single_instance_guard() -> Option<*mut std::ffi::c_void> {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_SHOW,
    };

    let mutex_name: Vec<u16> = "Local\\GrowthDock_SingleInstance_v1\0"
        .encode_utf16()
        .collect();
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr());
        if !handle.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            // Ya hay una instancia abierta: traerla al frente y salir sin error de WebView2
            let title: Vec<u16> = "GrowthDock\0".encode_utf16().collect();
            let existing = FindWindowW(std::ptr::null(), title.as_ptr());
            if !existing.is_null() {
                ShowWindow(existing, SW_SHOW);
                SetForegroundWindow(existing);
            }
            return None;
        }
        Some(handle)
    }
}

#[cfg(not(windows))]
fn acquire_single_instance_guard() -> Option<*mut std::ffi::c_void> {
    Some(std::ptr::null_mut())
}

pub fn run_claude_statusline_bridge() {
    ai_monitor::run_claude_statusline_bridge();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let Some(_instance_mutex) = acquire_single_instance_guard() else {
        return;
    };

    let _taskbar_guard = taskbar::TaskbarGuard;

    logger::init();
    let initial_cfg = match config::load_config() {
        Ok(cfg) => cfg,
        Err(message) => {
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("GrowthDock · Configuración")
                .set_description(message)
                .show();
            return;
        }
    };

    let initial_passthrough = Arc::new(Mutex::new(PassthroughState {
        auto_hide: initial_cfg.settings.auto_hide,
        mouse_button: initial_cfg.settings.dock_mouse_button,
        auto_hide_delay_ms: initial_cfg.settings.auto_hide_delay_ms,
        always_on_top: initial_cfg.settings.always_on_top,
        position: initial_cfg.settings.position,
        ..PassthroughState::default()
    }));

    let power_timer: SharedPowerTimer = Arc::new(Mutex::new(None));

    let shortcut = shortcuts::Binding::register(&initial_cfg.settings.dock_shortcut)
        .unwrap_or_else(|error| {
            logger::warn("shortcut", error);
            None
        });
    let state = AppState {
        shortcut: Mutex::new(shortcut),
        config: Mutex::new(initial_cfg.clone()),
        icons: IconCache::new(),
        passthrough: initial_passthrough.clone(),
        installed_apps_cache: Mutex::new(None),
        power_timer: power_timer.clone(),
    };

    let app = tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_app_config,
            save_settings,
            save_dock_items,
            add_dropped_paths,
            launch_dock_item,
            pick_path_dialog,
            extract_icon,
            invalidate_icon_cache,
            list_installed_apps,
            get_running_windows,
            focus_window,
            close_window,
            get_system_metrics,
            list_available_disks,
            set_taskbar_hidden,
            desktop_icons,
            get_taskbar_hidden,
            update_hit_rect,
            set_mouse_capture,
            set_modal_overlay_mode,
            toggle_ai_monitor,
            hide_ai_monitor,
            set_ai_monitor_pinned,
            get_subscriptions,
            save_subscriptions,
            adjust_subscription_usage,
            reset_subscription_window,
            scan_local_ai_telemetry,
            sync_ai_now,
            toggle_ai_auto_sync,
            install_claude_bridge,
            uninstall_claude_bridge,
            install_gemini_bridge,
            uninstall_gemini_bridge,
            apply_ai_plan_preset,
            open_ai_terminal,
            run_power_action,
            schedule_power_timer,
            cancel_power_timer,
            get_power_timer_status,
            list_power_plans,
            set_power_plan,
            get_weather,
            list_dev_ports,
            stop_port_group,
            kill_dev_port,
            list_system_tray_items,
            activate_tray_app,
            interact_tray_app,
            run_system_tray_action,
            set_diagnostics_enabled,
            report_ui_error,
            get_diagnostic_logs,
            clear_diagnostic_logs,
            open_logs_folder,
            get_local_icon_pack_bundle,
            sync_local_icon_pack,
            cache_single_dashboard_icon,
            open_icon_packs_folder,
            quit_app,
        ])
        .setup(move |app| {
            logger::info(
                "app",
                format!(
                    "GrowthDock iniciado (pos={:?}, hide_taskbar={}, auto_hide={}, always_on_top={}, {})",
                    initial_cfg.settings.position,
                    initial_cfg.settings.hide_windows_taskbar,
                    initial_cfg.settings.auto_hide,
                    initial_cfg.settings.always_on_top,
                    taskbar::diagnostic_summary()
                ),
            );
            setup_tray(app)?;

            if let Some(dock_win) = app.get_webview_window("dock") {
                cursor_passthrough::disable_dwm_window_border(&dock_win);
                position_dock_window(
                    &dock_win,
                    initial_cfg.settings.position,
                    initial_cfg.settings.edge_offset_px,
                );
                cursor_passthrough::apply_window_topmost(
                    &dock_win,
                    initial_cfg.settings.always_on_top,
                );
            }

            if let Some(ai_win) = app.get_webview_window("ai-monitor") {
                cursor_passthrough::disable_dwm_window_border(&ai_win);
                let _ = ai_win.set_always_on_top(initial_cfg.settings.ai_panel_pinned);
                hide_ai_monitor_window(&ai_win);
            }

            if initial_cfg.settings.hide_windows_taskbar {
                let _ = taskbar::set_taskbar_hidden(true);
            }

            cursor_passthrough::spawn_cursor_passthrough_loop(
                app.handle().clone(),
                initial_passthrough.clone(),
            );
            spawn_auto_reset_watcher(app.handle().clone());
            power::spawn_power_timer_watcher(app.handle().clone(), power_timer.clone());
            windows_tracker::set_gpu_sampler_enabled(initial_cfg.settings.show_gpu_docklet);
            windows_tracker::spawn_gpu_sampler();

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. })
                if window.label() == "dock" =>
            {
                let str_paths: Vec<String> = paths
                    .iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();
                let _ = window.emit("dock-files-dropped", str_paths);
            }
            WindowEvent::CloseRequested { api, .. } if window.label() == "ai-monitor" => {
                api.prevent_close();
                if let Some(ai_win) = window.app_handle().get_webview_window("ai-monitor") {
                    hide_ai_monitor_window(&ai_win);
                } else {
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("Error construyendo aplicación GrowthDock");

    app.run(|_app_handle, event| {
        if let RunEvent::Exit = event {
            taskbar::restore_taskbar_if_hidden();
            logger::shutdown();
        }
    });
}
