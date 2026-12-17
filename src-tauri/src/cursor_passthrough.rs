use crate::config::DockPosition;
use crate::shortcuts::{self, MouseTrigger};
use crate::windows_tracker::{self, ForegroundMode};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

static DOCK_VISIBLE_NOW: AtomicBool = AtomicBool::new(true);

pub fn is_dock_currently_visible() -> bool {
    DOCK_VISIBLE_NOW.load(Ordering::Relaxed)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockHitRect {
    /// Coordenadas normalizadas (0.0 .. 1.0) relativas al área cliente del WebView.
    /// Al ser fracciones de la ventana, son 100% inmunes a escalas DPI personalizadas de Windows (110%, 125%, 150%, etc.).
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone)]
pub struct PassthroughState {
    pub rect: DockHitRect,
    pub popover_rect: Option<DockHitRect>,
    pub auto_hide: bool,
    pub manually_hidden: bool,
    pub mouse_button: MouseTrigger,
    pub mouse_capture: Option<crate::mouse::Capture>,
    pub auto_hide_delay_ms: u32,
    pub always_on_top: bool,
    pub modal_open: bool,
    pub position: DockPosition,
    pub dock_revealed: bool,
}

impl Default for PassthroughState {
    fn default() -> Self {
        Self {
            rect: DockHitRect {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
            popover_rect: None,
            auto_hide: false,
            manually_hidden: false,
            mouse_button: MouseTrigger::Off,
            mouse_capture: None,
            auto_hide_delay_ms: 1200,
            always_on_top: true,
            modal_open: false,
            position: DockPosition::Bottom,
            dock_revealed: true,
        }
    }
}

pub type SharedPassthrough = Arc<Mutex<PassthroughState>>;

#[cfg(windows)]
fn get_cursor_pos() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            Some((pt.x, pt.y))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
fn get_cursor_pos() -> Option<(i32, i32)> {
    None
}

/// Obtiene el rectángulo físico en coordenadas de pantalla del área cliente de la ventana
/// en el mismo espacio exacto que `GetCursorPos` (sin depender de `scale_factor` ni `devicePixelRatio`).
#[cfg(windows)]
fn get_window_screen_rect(window: &WebviewWindow) -> Option<(i32, i32, i32, i32)> {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic};

    let raw_hwnd = window.hwnd().ok()?;
    let hwnd = raw_hwnd.0 as HWND;
    unsafe {
        // Win+D mueve las ventanas minimizadas fuera del monitor. Conservar el último borde válido.
        if IsIconic(hwnd) != 0 {
            return None;
        }
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut r) != 0 {
            let w = r.right - r.left;
            let h = r.bottom - r.top;
            if w > 0 && h > 0 {
                return Some((r.left, r.top, w, h));
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn get_window_screen_rect(window: &WebviewWindow) -> Option<(i32, i32, i32, i32)> {
    let pos = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some((pos.x, pos.y, size.width as i32, size.height as i32))
}

/// Elimina por completo el marco Win32 (`WS_CAPTION | WS_THICKFRAME | WS_BORDER`) y el borde DWM
/// de 1px blanco/gris que Windows 11 dibuja en ventanas transparentes sin decoraciones al repintar WebView2.
#[cfg(windows)]
pub fn disable_dwm_window_border(window: &WebviewWindow) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_BORDER, WS_CAPTION, WS_DLGFRAME, WS_POPUP,
        WS_THICKFRAME,
    };

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            dw_attribute: u32,
            pv_attribute: *const std::ffi::c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = raw_hwnd.0 as HWND;
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let clean_style =
                (style & !(WS_CAPTION | WS_THICKFRAME | WS_BORDER | WS_DLGFRAME)) | WS_POPUP;
            if clean_style != style {
                SetWindowLongW(hwnd, GWL_STYLE, clean_style as i32);
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }

            let corner = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let border = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &border as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

#[cfg(windows)]
fn set_dock_native_visibility(window: &WebviewWindow, visible: bool) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE};

    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = raw_hwnd.0 as HWND;
        unsafe {
            ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }
}

#[cfg(not(windows))]
fn set_dock_native_visibility(window: &WebviewWindow, visible: bool) {
    if visible {
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

#[cfg(not(windows))]
pub fn disable_dwm_window_border(_window: &WebviewWindow) {}

/// Refuerza el z-order TOPMOST nativo en Windows sin robar foco al teclado.
#[cfg(windows)]
pub fn apply_window_topmost(window: &WebviewWindow, always_on_top: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowPos, GWL_EXSTYLE, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, WS_EX_TOPMOST,
    };

    if let Ok(raw_hwnd) = window.hwnd() {
        let hwnd = raw_hwnd.0 as windows_sys::Win32::Foundation::HWND;
        unsafe {
            let is_already_topmost =
                (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST) != 0;
            if is_already_topmost == always_on_top {
                return;
            }
            let insert_after = if always_on_top {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            };
            SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    let _ = window.set_always_on_top(always_on_top);
}

#[cfg(not(windows))]
pub fn apply_window_topmost(window: &WebviewWindow, always_on_top: bool) {
    let _ = window.set_always_on_top(always_on_top);
}

#[cfg(windows)]
fn restore_if_needed(window: &WebviewWindow, raise: bool, topmost: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, IsWindowVisible, SetWindowPos, HWND_TOP, HWND_TOPMOST, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };
    let Ok(raw) = window.hwnd() else { return };
    let hwnd = raw.0 as windows_sys::Win32::Foundation::HWND;
    unsafe {
        let hidden = IsIconic(hwnd) != 0 || IsWindowVisible(hwnd) == 0;
        if hidden {
            set_dock_native_visibility(window, true);
        }
        if hidden || raise {
            SetWindowPos(
                hwnd,
                if topmost { HWND_TOPMOST } else { HWND_TOP },
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
    }
}

#[cfg(not(windows))]
fn restore_if_needed(_: &WebviewWindow, _: bool, _: bool) {}

fn should_suspend(mode: ForegroundMode, manual: bool, modal: bool, summoned: bool) -> bool {
    !modal && !summoned && (manual || mode == ForegroundMode::Fullscreen)
}

/// Inicia el hilo ligero de hit-testing nativo usando coordenadas normalizadas (0.0..1.0):
/// 1) 100% inmune a DPI personalizados (110%, 125%, 150%, monitores ultrawide 3440px, etc.).
/// 2) Click-through real fuera del dock y respuesta perfecta en todos los controles (incluidos Energía, Reloj y flecha desplegable).
/// 3) Auto-Hide con tiempo de espera configurable (`auto_hide_delay_ms`) y refuerzo de superposición `HWND_TOPMOST`.
pub fn spawn_cursor_passthrough_loop(app: AppHandle, state: SharedPassthrough) {
    std::thread::spawn(move || {
        let mut last_ignore: Option<bool> = None;
        let mut last_revealed: Option<bool> = None;
        let mut hwnd_visible = true;
        let mut hide_hwnd_ticks: u32 = 0;
        let mut cached_rect: Option<(i32, i32, i32, i32)> = None;
        let mut was_in_interactive = false;
        let mut edge_dwell_ticks: u32 = 0;
        let mut hide_grace_ticks: u32 = 0;
        let mut topmost_ticks: u32 = 0;
        let mut foreground = ForegroundMode::Desktop;
        let mut mouse = crate::mouse::Sampler::default();
        let mut reveal_until = std::time::Instant::now();

        loop {
            std::thread::sleep(Duration::from_millis(24));

            // Registrar la última ventana activa externa para click-to-minimize estilo macOS
            windows_tracker::record_external_foreground();

            let Some(window) = app.get_webview_window("dock") else {
                continue;
            };
            let Some((cx, cy)) = get_cursor_pos() else {
                continue;
            };
            if let Some(r) = get_window_screen_rect(&window) {
                cached_rect = Some(r);
            }
            let Some((win_x, win_y, win_w, win_h)) = cached_rect else {
                continue;
            };

            let snapshot = match state.lock() {
                Ok(g) => g.clone(),
                Err(_) => continue,
            };

            topmost_ticks = topmost_ticks.wrapping_add(1);
            let check_desktop = topmost_ticks % 10 == 1;
            let previous = foreground;
            if check_desktop {
                foreground = windows_tracker::foreground_mode();
            }
            let capture = snapshot
                .mouse_capture
                .filter(|c| snapshot.modal_open && c.active());
            let (clicked, detected) = mouse.sample(&window, snapshot.mouse_button, capture);
            if let Some((id, button)) = detected {
                if let Ok(mut pt) = state.lock() {
                    if pt.mouse_capture.is_some_and(|c| c.id == id) {
                        pt.mouse_capture = None;
                        drop(pt);
                        let _ = window.emit("mouse-button-detected", (id, button));
                    }
                }
            }
            let trigger = shortcuts::take_request() || clicked;
            let now = std::time::Instant::now();
            if trigger {
                reveal_until = now + Duration::from_millis(2500);
                if let Ok(mut pt) = state.lock() {
                    pt.manually_hidden = false;
                }
            }
            if snapshot.manually_hidden && !trigger {
                reveal_until = now;
            }
            let summoned = now < reveal_until;
            let start_open = foreground == ForegroundMode::Start;

            // Ocultar en juegos salvo petición explícita. El modo manual de la bandeja
            // tiene prioridad sobre Inicio, incluso si la ventana se minimizó por Win+D.
            if should_suspend(
                foreground,
                snapshot.manually_hidden && !trigger,
                snapshot.modal_open,
                summoned,
            ) {
                edge_dwell_ticks = 0;
                hide_grace_ticks = 0;
                if hwnd_visible {
                    set_dock_native_visibility(&window, false);
                    hwnd_visible = false;
                }
                DOCK_VISIBLE_NOW.store(false, Ordering::Relaxed);
                if last_ignore != Some(true) {
                    last_ignore = Some(true);
                    let _ = window.set_ignore_cursor_events(true);
                }
                if last_revealed != Some(false) {
                    last_revealed = Some(false);
                    if let Ok(mut g) = state.lock() {
                        g.dock_revealed = false;
                    }
                    let _ = window.emit("dock-reveal-changed", false);
                }
                continue;
            }

            // Refuerzo periódico suave de HWND_TOPMOST SOLO si la ventana está visible y no hay juego fullscreen
            if hwnd_visible && snapshot.always_on_top && topmost_ticks.is_multiple_of(80) {
                apply_window_topmost(&window, true);
            }

            let px_x = (cx - win_x) as f64;
            let px_y = (cy - win_y) as f64;
            let fw = win_w as f64;
            let fh = win_h as f64;

            let in_window = px_x >= 0.0 && px_x <= fw && px_y >= 0.0 && px_y <= fh;
            let norm_x = px_x / fw;
            let norm_y = px_y / fh;

            // Zona de activación en el borde estilo macOS (6px físicos cuando está oculto,
            // con pequeño dwell de ~72ms para evitar revelaciones accidentales al rozar una esquina)
            let raw_edge_touch = match snapshot.position {
                DockPosition::Bottom => in_window && px_y >= (fh - 6.0),
                DockPosition::Top => in_window && px_y <= 6.0,
                DockPosition::Left => in_window && px_x <= 6.0,
                DockPosition::Right => in_window && px_x >= (fw - 6.0),
            };

            if raw_edge_touch {
                edge_dwell_ticks = edge_dwell_ticks.saturating_add(1);
            } else {
                edge_dwell_ticks = 0;
            }
            // Si ya estaba revelado, cualquier toque al borde mantiene revelado; si estaba oculto, ~72ms (3 ticks)
            let edge_trigger = if snapshot.dock_revealed {
                raw_edge_touch
            } else {
                edge_dwell_ticks >= 3
            };

            // Margen de seguridad proporcional + corredor continuo hasta el borde anclado
            // (elimina huecos muertos cuando edgeOffsetPx > 0, igual que macOS Dock)
            let pad_nx = (44.0 / fw).min(0.07);
            let pad_ny = (24.0 / fh).min(0.12);

            let (min_x, max_x, min_y, max_y) = match snapshot.position {
                DockPosition::Bottom => (
                    snapshot.rect.x - pad_nx,
                    snapshot.rect.x + snapshot.rect.width + pad_nx,
                    snapshot.rect.y - pad_ny,
                    1.0,
                ),
                DockPosition::Top => (
                    snapshot.rect.x - pad_nx,
                    snapshot.rect.x + snapshot.rect.width + pad_nx,
                    0.0,
                    snapshot.rect.y + snapshot.rect.height + pad_ny,
                ),
                DockPosition::Left => (
                    0.0,
                    snapshot.rect.x + snapshot.rect.width + pad_nx,
                    snapshot.rect.y - pad_ny,
                    snapshot.rect.y + snapshot.rect.height + pad_ny,
                ),
                DockPosition::Right => (
                    snapshot.rect.x - pad_nx,
                    1.0,
                    snapshot.rect.y - pad_ny,
                    snapshot.rect.y + snapshot.rect.height + pad_ny,
                ),
            };

            let in_dock_rect = in_window
                && norm_x >= min_x
                && norm_x <= max_x
                && norm_y >= min_y
                && norm_y <= max_y;

            let in_popover_rect = snapshot.popover_rect.as_ref().is_some_and(|pr| {
                in_window
                    && norm_x >= (pr.x - pad_nx * 0.5)
                    && norm_x <= (pr.x + pr.width + pad_nx * 0.5)
                    && norm_y >= (pr.y - pad_ny * 0.6)
                    && norm_y <= (pr.y + pr.height + pad_ny)
            });

            let in_interactive_zone = in_dock_rect || in_popover_rect;

            // Notificar al frontend cuando el cursor sale de la zona interactiva:
            // evita que los iconos queden atascados magnificados si el cursor sale rápido a zona click-through
            if was_in_interactive && !in_interactive_zone && !snapshot.modal_open {
                let _ = window.emit("dock-pointer-left", ());
            }
            was_in_interactive = in_interactive_zone;

            let configured_grace = (snapshot.auto_hide_delay_ms.clamp(250, 10_000) / 24).max(4);
            let popover_open = snapshot.popover_rect.is_some();

            let revealed = if summoned
                || start_open
                || !snapshot.auto_hide
                || snapshot.modal_open
                || popover_open
                || edge_trigger
                || (snapshot.dock_revealed && in_interactive_zone)
            {
                hide_grace_ticks = configured_grace;
                true
            } else if hide_grace_ticks > 0 {
                hide_grace_ticks -= 1;
                true
            } else {
                false
            };

            let changed = last_revealed != Some(revealed);
            if changed {
                last_revealed = Some(revealed);
                if let Ok(mut g) = state.lock() {
                    g.dock_revealed = revealed;
                }
                if revealed {
                    hide_hwnd_ticks = 0;
                    if !hwnd_visible {
                        set_dock_native_visibility(&window, true);
                        hwnd_visible = true;
                    }
                    DOCK_VISIBLE_NOW.store(true, Ordering::Relaxed);
                    if snapshot.always_on_top {
                        apply_window_topmost(&window, true);
                    }
                } else if snapshot.auto_hide && !snapshot.modal_open {
                    // Tras terminar la animación de salida (~360ms), ocultar físicamente el HWND con SW_HIDE
                    // para eliminar 100% cualquier línea/artefacto DWM o de WebView2 sobre la pantalla.
                    hide_hwnd_ticks = 15;
                }
                let _ = window.emit("dock-reveal-changed", revealed);
            } else if !revealed && snapshot.auto_hide && !snapshot.modal_open && hwnd_visible {
                if hide_hwnd_ticks > 0 {
                    hide_hwnd_ticks -= 1;
                    if hide_hwnd_ticks == 0 {
                        set_dock_native_visibility(&window, false);
                        hwnd_visible = false;
                        DOCK_VISIBLE_NOW.store(false, Ordering::Relaxed);
                    }
                }
            } else if (revealed || !snapshot.auto_hide || snapshot.modal_open) && !hwnd_visible {
                hide_hwnd_ticks = 0;
                set_dock_native_visibility(&window, true);
                hwnd_visible = true;
                DOCK_VISIBLE_NOW.store(true, Ordering::Relaxed);
            }

            if revealed && (check_desktop || trigger || changed) {
                let raise =
                    trigger || (snapshot.always_on_top && (changed || previous != foreground));
                restore_if_needed(
                    &window,
                    raise,
                    snapshot.always_on_top || snapshot.modal_open,
                );
            }

            let should_capture = if snapshot.modal_open {
                in_window
            } else if snapshot.auto_hide && !revealed {
                // Cuando está oculto, NO capturar clics en el borde: el loop Win32 lee GetCursorPos
                // directamente, permitiendo hacer clic en barras de estado de apps sin bloqueo.
                false
            } else {
                in_interactive_zone
            };

            let ignore = !should_capture;
            if last_ignore != Some(ignore) {
                last_ignore = Some(ignore);
                let _ = window.set_ignore_cursor_events(ignore);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_is_accessible_and_games_can_be_overridden_explicitly() {
        use ForegroundMode::*;
        assert!(!should_suspend(Start, false, false, false));
        assert!(should_suspend(Start, true, false, false));
        assert!(should_suspend(Fullscreen, false, false, false));
        assert!(!should_suspend(Fullscreen, false, false, true));
        assert!(!should_suspend(Fullscreen, false, true, false));
    }
}
