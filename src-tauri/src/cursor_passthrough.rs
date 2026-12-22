use crate::config::{DockPosition, OutsideClickMode};
use crate::shortcuts::{self, MouseTrigger};
use crate::windows_tracker::{self, ForegroundMode};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

static DOCK_VISIBLE_NOW: AtomicBool = AtomicBool::new(true);

pub fn is_dock_currently_visible() -> bool {
    DOCK_VISIBLE_NOW.load(Ordering::Relaxed)
}

pub fn emit_reveal(window: &WebviewWindow, revealed: bool, quick: bool) {
    #[derive(Clone, Copy, Serialize)]
    struct Reveal {
        revealed: bool,
        quick: bool,
    }
    let _ = window.emit("dock-reveal-changed", Reveal { revealed, quick });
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
    pub surface_rect: Option<DockHitRect>,
    pub popover_rect: Option<DockHitRect>,
    pub auto_hide: bool,
    pub outside_click_mode: OutsideClickMode,
    pub manually_hidden: bool,
    pub mouse_button: MouseTrigger,
    pub mouse_capture: Option<crate::mouse::Capture>,
    pub auto_hide_delay_ms: u32,
    pub always_on_top: bool,
    pub modal_open: bool,
    pub menu_open: bool,
    pub dragging_icon: bool,
    pub keyboard_ordering: bool,
    pub position: DockPosition,
}

impl PassthroughState {
    fn holds_dock(&self) -> bool {
        self.modal_open
            || self.menu_open
            || self.dragging_icon
            || self.keyboard_ordering
            || self.popover_rect.is_some()
    }

    fn clear_interactions(&mut self) {
        self.menu_open = false;
        self.dragging_icon = false;
        self.keyboard_ordering = false;
        self.popover_rect = None;
    }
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
            surface_rect: None,
            popover_rect: None,
            auto_hide: false,
            outside_click_mode: OutsideClickMode::default(),
            manually_hidden: false,
            mouse_button: MouseTrigger::Off,
            mouse_capture: None,
            auto_hide_delay_ms: 1200,
            always_on_top: true,
            modal_open: false,
            menu_open: false,
            dragging_icon: false,
            keyboard_ordering: false,
            position: DockPosition::Bottom,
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

// Origen y tamaño en coordenadas de pantalla, en el mismo espacio que GetCursorPos.
type ScreenRect = (i32, i32, i32, i32);

// position_dock_window ancla el dock al monitor principal. Su borde sigue
// disponible aunque el HWND esté oculto, minimizado o aún en el área de trabajo anterior.
#[cfg(windows)]
fn primary_screen_rect() -> Option<ScreenRect> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    (w > 0 && h > 0).then_some((0, 0, w, h))
}

#[cfg(not(windows))]
fn primary_screen_rect() -> Option<ScreenRect> {
    None
}

#[cfg(windows)]
pub(crate) fn get_window_screen_rect(window: &WebviewWindow) -> Option<ScreenRect> {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic};

    let raw_hwnd = window.hwnd().ok()?;
    let hwnd = raw_hwnd.0 as HWND;
    unsafe {
        // Win+D mueve las ventanas minimizadas fuera del monitor.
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
pub(crate) fn get_window_screen_rect(window: &WebviewWindow) -> Option<ScreenRect> {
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

// Para mostrar el dock por el borde exigimos tres muestras consecutivas.
const EDGE_TICKS: u32 = 3;
const DESKTOP_SETTLE: Duration = Duration::from_millis(200);

#[derive(Default)]
struct ForegroundGuard {
    hwnd: isize,
    mode: ForegroundMode,
    desktop_since: Option<Instant>,
}

impl ForegroundGuard {
    // El HWND se lee en cada ciclo para click-to-minimize. La consulta de proceso y
    // monitor se reserva para cambios de foco, el último paso del borde y el sondeo normal.
    fn refresh(
        &mut self,
        hwnd: isize,
        periodic: bool,
        edge_dwell_ticks: u32,
        now: Instant,
        detect: impl FnOnce() -> ForegroundMode,
    ) -> bool {
        let changed = hwnd != self.hwnd;
        self.hwnd = hwnd;
        if hwnd == 0 {
            // Windows puede perder brevemente el primer plano al cambiar el modo de vídeo.
            self.desktop_since = None;
            return false;
        }
        if !changed && !periodic && edge_dwell_ticks != EDGE_TICKS - 1 {
            return false;
        }
        let sample = detect();
        if self.mode == ForegroundMode::Fullscreen && sample == ForegroundMode::Desktop {
            // Evitar que un único resultado transitorio vuelva a habilitar el borde.
            if now.duration_since(*self.desktop_since.get_or_insert(now)) < DESKTOP_SETTLE {
                return true;
            }
        }
        self.desktop_since = None;
        self.mode = sample;
        true
    }
}

fn should_suspend(mode: ForegroundMode, manual: bool, modal: bool, summoned: bool) -> bool {
    // Un panel que quedó abierto en segundo plano no debe superponerse al juego.
    !summoned && (mode == ForegroundMode::Fullscreen || (manual && !modal))
}

// La fase es la única fuente de visibilidad. Durante la salida se dejan pasar
// los clics, pero la ventana sigue pintando hasta que termine la transición.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Shown,
    Leaving(Instant),
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Dismissal {
    #[default]
    None,
    WaitForExit,
    WaitForEdge,
}

#[derive(Default)]
struct Visibility {
    phase: Phase,
    dismissal: Dismissal,
    edge_ticks: u32,
    hide_at: Option<Instant>,
    summoned_until: Option<Instant>,
    fullscreen: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Pointer {
    inside: bool,
    edge: bool,
    interactive: bool,
    over_surface: bool,
}

impl Pointer {
    fn sample(
        state: &PassthroughState,
        (cx, cy): (i32, i32),
        screen: Option<ScreenRect>,
        window: Option<ScreenRect>,
    ) -> Self {
        let edge = screen.is_some_and(|(x, y, width, height)| {
            let (dx, dy) = (cx - x, cy - y);
            (0..width).contains(&dx)
                && (0..height).contains(&dy)
                && match state.position {
                    DockPosition::Bottom => dy >= height - 6,
                    DockPosition::Top => dy < 6,
                    DockPosition::Left => dx < 6,
                    DockPosition::Right => dx >= width - 6,
                }
        });
        // Solo los clics y la interacción con elementos visibles dependen del HWND.
        let mut pointer = Self {
            edge,
            ..Self::default()
        };
        let Some((x, y, width, height)) = window else {
            return pointer;
        };
        let (dx, dy) = (cx - x, cy - y);
        if !(0..width).contains(&dx) || !(0..height).contains(&dy) {
            return pointer;
        }
        let (w, h) = (width as f64, height as f64);
        let (nx, ny) = (dx as f64 / w, dy as f64 / h);
        let (px, py) = ((44.0 / w).min(0.07), (24.0 / h).min(0.12));
        let r = &state.rect;
        // Permitir el recorrido entre la barra y el borde incluso si hay separación.
        let in_dock = (state.position == DockPosition::Left || nx >= r.x - px)
            && (state.position == DockPosition::Right || nx <= r.x + r.width + px)
            && (state.position == DockPosition::Top || ny >= r.y - py)
            && (state.position == DockPosition::Bottom || ny <= r.y + r.height + py);
        let in_popover = state.popover_rect.as_ref().is_some_and(|p| {
            nx >= p.x - px * 0.5
                && nx <= p.x + p.width + px * 0.5
                && ny >= p.y - py * 0.6
                && ny <= p.y + p.height + py
        });
        pointer.inside = true;
        pointer.interactive = in_dock || in_popover;
        // El margen de aproximación mantiene visible el dock, pero los clics
        // sobre los píxeles transparentes pertenecen a la aplicación de fondo.
        pointer.over_surface = in_popover
            || state.surface_rect.as_ref().map_or(in_dock, |s| {
                nx >= s.x && nx < s.x + s.width && ny >= s.y && ny < s.y + s.height
            });
        pointer
    }
}

impl Visibility {
    fn accepts_click(&self, mode: ForegroundMode, state: &PassthroughState) -> bool {
        self.phase == Phase::Shown
            && mode == ForegroundMode::Desktop
            && !state.manually_hidden
            && !state.holds_dock()
    }

    fn dismiss(&mut self, at_edge: bool) {
        self.dismissal = if at_edge {
            Dismissal::WaitForExit
        } else {
            Dismissal::WaitForEdge
        };
        self.edge_ticks = 0;
        self.hide_at = None;
        self.summoned_until = None;
        // El clic confirmado oculta el HWND en este mismo ciclo. Solo la
        // ocultación por inactividad pasa por el temporizador y la animación.
        self.phase = Phase::Hidden;
    }

    fn update(
        &mut self,
        now: Instant,
        mode: ForegroundMode,
        state: &PassthroughState,
        pointer: Pointer,
        trigger: bool,
    ) {
        let fullscreen = mode == ForegroundMode::Fullscreen;
        if trigger {
            self.summoned_until = Some(now + Duration::from_millis(2500));
        } else if state.manually_hidden || (fullscreen && !self.fullscreen) {
            self.summoned_until = None;
        }
        self.fullscreen = fullscreen;
        let summoned = self.summoned_until.is_some_and(|deadline| now < deadline);
        if should_suspend(mode, state.manually_hidden, state.modal_open, summoned) {
            self.edge_ticks = 0;
            self.hide_at = None;
            self.phase = Phase::Hidden;
            return;
        }

        if !pointer.edge && self.dismissal == Dismissal::WaitForExit {
            self.dismissal = Dismissal::WaitForEdge;
        }
        self.edge_ticks = if pointer.edge && !fullscreen && self.dismissal != Dismissal::WaitForExit
        {
            (self.edge_ticks + 1).min(EDGE_TICKS + 1)
        } else {
            0
        };
        let hover = self.phase == Phase::Shown && (pointer.edge || pointer.interactive);
        if summoned
            || mode == ForegroundMode::Start
            || state.holds_dock()
            || self.edge_ticks >= EDGE_TICKS
            || (self.dismissal == Dismissal::None && (!state.auto_hide || hover))
        {
            self.dismissal = Dismissal::None;
            self.phase = Phase::Shown;
            self.hide_at = None;
            return;
        }

        match self.phase {
            Phase::Shown => {
                let delay =
                    Duration::from_millis(state.auto_hide_delay_ms.clamp(250, 10_000) as u64);
                if now >= *self.hide_at.get_or_insert(now + delay) {
                    self.phase = Phase::Leaving(now + Duration::from_millis(340));
                    self.hide_at = None;
                }
            }
            // Si el borde está verificándose, evitar ocultar y volver a mostrar
            // el HWND en dos muestras consecutivas.
            Phase::Leaving(deadline) if now >= deadline && !pointer.edge => {
                self.phase = Phase::Hidden
            }
            _ => {}
        }
    }
}

/// Rust decide cuándo mostrar la ventana. El WebView solo anima la fase publicada.
pub fn spawn_cursor_passthrough_loop(app: AppHandle, state: SharedPassthrough) {
    std::thread::spawn(move || {
        let mut last_ignore = None;
        let mut was_at_edge = false;
        let mut was_interactive = false;
        let mut tick = 0u32;
        let mut guard = ForegroundGuard::default();
        let mut visibility = Visibility::default();
        let mut mouse = crate::mouse::Sampler::default();
        let mut clicks = crate::mouse::ClickInput::default();

        loop {
            let reopened = shortcuts::wait_for_sample(&clicks);
            let Some(window) = app.get_webview_window("dock") else {
                continue;
            };
            let mut snapshot = match state.lock() {
                Ok(g) => g.clone(),
                Err(_) => continue,
            };

            let now = Instant::now();
            let hwnd = windows_tracker::record_external_foreground();
            let previous_mode = guard.mode;
            let periodic = tick.is_multiple_of(10);
            let check_desktop = guard.refresh(hwnd, periodic, visibility.edge_ticks, now, || {
                windows_tracker::mode_for_window(hwnd)
            });
            tick = tick.wrapping_add(1);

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
            let trigger = shortcuts::take_request() || clicked || reopened;
            if trigger {
                snapshot.manually_hidden = false;
                if let Ok(mut pt) = state.lock() {
                    pt.manually_hidden = false;
                }
            }

            let before = visibility.phase;
            let diagnostics = crate::logger::enabled();
            // Con un juego activo seguimos verificando el foco, sin sondear
            // coordenadas mientras el borde está suspendido.
            let track = before != Phase::Hidden
                || guard.mode != ForegroundMode::Fullscreen
                || trigger
                || diagnostics;
            let screen = track.then(primary_screen_rect).flatten();
            let cursor = track.then(get_cursor_pos).flatten();
            let bounds = (before == Phase::Shown)
                .then(|| get_window_screen_rect(&window))
                .flatten();
            let mut pointer = cursor
                .map(|point| Pointer::sample(&snapshot, point, screen, bounds))
                .unwrap_or_default();
            let dismiss = clicks.sample(
                &window,
                now,
                snapshot.outside_click_mode,
                cursor.filter(|_| !trigger && visibility.accepts_click(guard.mode, &snapshot)),
                !pointer.over_surface,
            );
            if dismiss {
                visibility.dismiss(pointer.edge);
            } else {
                visibility.update(now, guard.mode, &snapshot, pointer, trigger);
            }
            let revealed = visibility.phase == Phase::Shown;
            let changed = revealed != (before == Phase::Shown);
            let entered_edge = visibility.edge_ticks == EDGE_TICKS;
            if diagnostics && pointer.edge && (!was_at_edge || entered_edge) {
                crate::logger::info("diagnostic", format!(
                    "Borde {:?} · modo={:?} · manual={} · muestras={} · visible={} · pantalla={screen:?} · ventana={:?}",
                    snapshot.position, guard.mode, snapshot.manually_hidden, visibility.edge_ticks,
                    revealed, bounds.or_else(|| get_window_screen_rect(&window))
                ));
            }
            was_at_edge = pointer.edge;
            if changed {
                DOCK_VISIBLE_NOW.store(revealed, Ordering::Relaxed);
                if !revealed {
                    if let Ok(mut pt) = state.lock() {
                        pt.clear_interactions();
                    }
                }
            }

            match visibility.phase {
                Phase::Shown if changed || trigger || entered_edge || check_desktop => {
                    let topmost = snapshot.always_on_top || snapshot.modal_open;
                    // Volver a subir la ventana en cada entrada al borde, incluso si
                    // el sistema cambió el orden sin minimizar ni ocultar el HWND.
                    let raise = trigger
                        || (topmost && (changed || entered_edge || previous_mode != guard.mode));
                    restore_if_needed(&window, raise, topmost);
                    if changed || entered_edge || trigger {
                        let restored = get_window_screen_rect(&window);
                        if screen.is_some() && restored != screen {
                            // Restaurar el recorte y el WebView juntos, en el hilo de la interfaz.
                            let dock = window.clone();
                            let _ =
                                window.run_on_main_thread(move || crate::sync_dock_layout(&dock));
                        }
                        if let Some(point) = cursor {
                            pointer = Pointer::sample(&snapshot, point, screen, restored);
                        }
                    }
                    if periodic && topmost && !raise {
                        apply_window_topmost(&window, true);
                    }
                }
                Phase::Hidden
                    if before != Phase::Hidden
                        || (periodic && window.is_visible().unwrap_or(false)) =>
                {
                    set_dock_native_visibility(&window, false);
                }
                _ => {}
            }
            if changed || trigger || (revealed && entered_edge) {
                emit_reveal(&window, revealed, dismiss);
            }
            let interactive = revealed && pointer.over_surface;
            if was_interactive && !interactive && !snapshot.modal_open {
                let _ = window.emit("dock-pointer-left", ());
            }
            was_interactive = interactive;
            let capture_all = snapshot.modal_open || snapshot.menu_open || snapshot.dragging_icon;
            let ignore = !revealed || !(interactive || (capture_all && pointer.inside));
            if last_ignore != Some(ignore) && window.set_ignore_cursor_events(ignore).is_ok() {
                last_ignore = Some(ignore);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn autohide() -> PassthroughState {
        PassthroughState {
            auto_hide: true,
            auto_hide_delay_ms: 500,
            rect: DockHitRect {
                x: 0.2,
                y: 0.8,
                width: 0.6,
                height: 0.1,
            },
            ..Default::default()
        }
    }

    #[test]
    fn each_edge_requires_three_consecutive_samples_on_its_monitor() {
        use DockPosition::*;
        let bounds = (-1000, 20, 1000, 600);
        for (position, edge, outside, away) in [
            (Top, (-500, 25), (-500, 19), (-500, 26)),
            (Bottom, (-500, 614), (-500, 620), (-500, 613)),
            (Left, (-995, 320), (-1001, 320), (-994, 320)),
            (Right, (-6, 320), (0, 320), (-7, 320)),
        ] {
            let state = PassthroughState {
                position,
                ..autohide()
            };
            let sample = |p| Pointer::sample(&state, p, Some(bounds), Some(bounds));
            assert!(!sample(outside).inside);
            assert!(!sample(away).edge);
            assert!(sample(edge).edge);
            let mut v = Visibility {
                phase: Phase::Hidden,
                ..Default::default()
            };
            for p in [edge, edge, away, edge, edge] {
                v.update(
                    Instant::now(),
                    ForegroundMode::Desktop,
                    &state,
                    sample(p),
                    false,
                );
                assert_eq!(v.phase, Phase::Hidden);
            }
            v.update(
                Instant::now(),
                ForegroundMode::Desktop,
                &state,
                sample(edge),
                false,
            );
            assert_eq!(v.phase, Phase::Shown);
        }
    }

    #[test]
    fn physical_edge_works_before_the_first_settings_open_even_without_a_window_rect() {
        let state = autohide();
        let screen = Some((0, 0, 3440, 1440));
        for window in [
            None,                      // Minimizada u oculta
            Some((0, 0, 1280, 380)),   // Tamaño inicial del WebView
            Some((0, 0, 3440, 1387)),  // Área de trabajo antes de ocultar la barra
            Some((0, 8, 3440, 1440)),  // Desplazada
            Some((0, 832, 3440, 608)), // Modo de franja
        ] {
            let mut visibility = Visibility {
                phase: Phase::Hidden,
                ..Default::default()
            };
            let pointer = Pointer::sample(&state, (1720, 1439), screen, window);
            assert!(pointer.edge);
            if !pointer.inside {
                assert!(!pointer.interactive);
            }
            for _ in 0..EDGE_TICKS {
                visibility.update(
                    Instant::now(),
                    ForegroundMode::Desktop,
                    &state,
                    pointer,
                    false,
                );
            }
            assert_eq!(visibility.phase, Phase::Shown, "{window:?}");
            for p in [(1720, 1386), (1720, 1440), (3440, 1439), (-1, 1439)] {
                assert!(!Pointer::sample(&state, p, screen, window).edge);
            }
        }
    }

    #[test]
    fn a_real_edge_cannot_override_manual_hide_or_fullscreen() {
        use ForegroundMode::*;
        for (mode, manually_hidden) in [(Desktop, true), (Fullscreen, false)] {
            let state = PassthroughState {
                manually_hidden,
                ..autohide()
            };
            let mut visibility = Visibility::default();
            let pointer = Pointer::sample(&state, (500, 599), Some((0, 0, 1000, 600)), None);
            assert!(pointer.edge && !pointer.inside && !pointer.interactive);
            for _ in 0..=EDGE_TICKS {
                visibility.update(Instant::now(), mode, &state, pointer, false);
                assert_eq!(visibility.phase, Phase::Hidden);
                assert_eq!(visibility.edge_ticks, 0);
            }
        }
    }

    #[test]
    fn transparent_gap_keeps_hover_but_allows_immediate_outside_clicks() {
        let screen = Some((0, 0, 3440, 1440));
        let state = PassthroughState {
            surface_rect: Some(DockHitRect {
                x: 0.25,
                y: 1292.0 / 1440.0,
                width: 0.5,
                height: 100.0 / 1440.0,
            }),
            ..autohide()
        };
        let sample = |y| Pointer::sample(&state, (1720, y), screen, screen);
        for y in [1270, 1410, 1439] {
            let p = sample(y);
            assert!(p.interactive);
            assert!(!p.over_surface);
        }
        for y in [1293, 1350, 1391] {
            assert!(sample(y).over_surface);
        }
    }

    #[test]
    fn dismissal_requires_a_new_edge_entry_with_or_without_the_timer() {
        use ForegroundMode::Desktop;
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let edge = Pointer {
            edge: true,
            ..Default::default()
        };
        let away = Pointer::default();
        for auto_hide in [true, false] {
            let state = PassthroughState {
                auto_hide,
                ..autohide()
            };
            let mut v = Visibility::default();
            v.update(t, Desktop, &state, edge, true);
            v.dismiss(true);
            assert_eq!(v.phase, Phase::Hidden);
            for ms in [270, 300, 330, 360, 2300, 5000] {
                v.update(at(ms), Desktop, &state, edge, false);
                assert_eq!(v.phase, Phase::Hidden);
            }
            v.update(at(5200), Desktop, &state, away, false);
            assert_eq!(v.phase, Phase::Hidden);
            for ms in [5300, 5324, 5348] {
                v.update(at(ms), Desktop, &state, edge, false);
            }
            assert_eq!(v.phase, Phase::Shown);
            v.dismiss(false);
            assert_eq!(v.phase, Phase::Hidden);
            v.update(at(5700), Desktop, &state, away, false);
            assert_eq!(v.phase, Phase::Hidden);
            v.update(at(5800), Desktop, &state, away, true);
            assert_eq!(v.phase, Phase::Shown);
        }
    }

    #[test]
    fn dismissal_away_from_edge_allows_first_approach_and_start_menu() {
        use ForegroundMode::*;
        let t = Instant::now();
        let state = autohide();
        let mut v = Visibility::default();
        assert!(v.accepts_click(Desktop, &state));
        assert!(!v.accepts_click(Fullscreen, &state));
        assert!(!v.accepts_click(Start, &state));
        v.dismiss(false);
        assert_eq!(v.phase, Phase::Hidden);
        assert!(!v.accepts_click(Desktop, &state));
        let edge = Pointer {
            edge: true,
            ..Default::default()
        };
        for ms in [200, 224, 248] {
            v.update(t + Duration::from_millis(ms), Desktop, &state, edge, false);
        }
        assert_eq!(v.phase, Phase::Shown);
        v.dismiss(true);
        v.update(t + Duration::from_millis(530), Start, &state, edge, false);
        assert_eq!(v.phase, Phase::Shown);
    }

    #[test]
    fn grace_and_animation_use_elapsed_time_and_can_be_cancelled() {
        use ForegroundMode::Desktop;
        let state = autohide();
        let mut v = Visibility::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let away = Pointer::default();
        let bounds = Some((0, 0, 1000, 600));
        let sample = |y| Pointer::sample(&state, (500, y), bounds, bounds);
        v.update(at(0), Desktop, &state, away, false);
        v.update(at(499), Desktop, &state, away, false);
        assert_eq!(v.phase, Phase::Shown);
        v.update(at(500), Desktop, &state, away, false);
        assert_eq!(v.phase, Phase::Leaving(at(840)));
        for ms in [835, 859, 883] {
            v.update(at(ms), Desktop, &state, sample(599), false);
            assert_ne!(v.phase, Phase::Hidden);
        }
        assert_eq!(v.phase, Phase::Shown);
        // El espacio de 60 px hasta el borde sigue siendo interactivo.
        v.update(at(1200), Desktop, &state, away, false);
        v.update(at(1699), Desktop, &state, sample(565), false);
        v.update(at(2300), Desktop, &state, away, false);
        assert_eq!(v.phase, Phase::Shown);
        v.update(at(2800), Desktop, &state, away, false);
        v.update(at(3140), Desktop, &state, away, false);
        assert_eq!(v.phase, Phase::Hidden);
        v.update(at(3500), Desktop, &state, sample(510), false);
        assert_eq!(v.phase, Phase::Hidden);
    }

    #[test]
    fn a_desktop_shortcut_does_not_leak_into_a_game_and_overrides_expire() {
        use ForegroundMode::*;
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        let mut v = Visibility::default();
        let mut state = autohide();
        let edge = Pointer {
            edge: true,
            interactive: true,
            over_surface: true,
            inside: true,
        };
        v.update(t, Desktop, &state, edge, true);
        v.update(at(24), Fullscreen, &state, edge, false);
        assert_eq!(v.phase, Phase::Hidden);
        v.update(at(50), Fullscreen, &state, edge, true);
        v.update(at(2549), Fullscreen, &state, edge, false);
        assert_eq!(v.phase, Phase::Shown);
        v.update(at(2550), Fullscreen, &state, edge, false);
        assert_eq!(v.phase, Phase::Hidden);
        v.update(at(2600), Start, &state, edge, false);
        assert_eq!(v.phase, Phase::Shown);
        state.manually_hidden = true;
        v.update(at(2700), Start, &state, edge, false);
        assert_eq!(v.phase, Phase::Hidden);
        v.update(at(2750), Desktop, &state, edge, true);
        assert_eq!(v.phase, Phase::Shown);
    }

    #[test]
    fn panel_menu_and_icon_ordering_hold_visibility_but_do_not_override_games() {
        let mut state = autohide();
        let mut v = Visibility::default();
        let mut t = Instant::now();
        for interaction in 0..5 {
            state.modal_open = interaction == 0;
            state.menu_open = interaction == 1;
            state.keyboard_ordering = interaction == 2;
            state.dragging_icon = interaction == 3;
            state.popover_rect = (interaction == 4).then(DockHitRect::default);
            assert!(!Visibility::default().accepts_click(ForegroundMode::Desktop, &state));
            v.update(
                t,
                ForegroundMode::Desktop,
                &state,
                Pointer::default(),
                false,
            );
            t += Duration::from_secs(12);
            v.update(
                t,
                ForegroundMode::Desktop,
                &state,
                Pointer::default(),
                false,
            );
            assert_eq!(v.phase, Phase::Shown);
            v.update(
                t,
                ForegroundMode::Fullscreen,
                &state,
                Pointer::default(),
                false,
            );
            assert_eq!(v.phase, Phase::Hidden);
        }
    }

    #[test]
    fn checks_focus_before_the_edge_can_reveal_the_dock() {
        use ForegroundMode::*;
        let now = Instant::now();
        let mut guard = ForegroundGuard::default();
        assert!(guard.refresh(10, false, 0, now, || Desktop));
        assert!(!guard.refresh(10, false, 1, now, || panic!()));
        // El juego cambia a pantalla completa sobre el mismo HWND antes del tercer paso.
        assert!(guard.refresh(10, false, EDGE_TICKS - 1, now, || Fullscreen));
        assert!(should_suspend(guard.mode, false, false, false));
        assert!(!guard.refresh(10, false, 0, now, || panic!()));
    }

    #[test]
    fn game_is_protected_during_focus_loss_until_desktop_is_stable() {
        use ForegroundMode::*;
        let mut guard = ForegroundGuard::default();
        let t = Instant::now();
        let at = |ms| t + Duration::from_millis(ms);
        guard.refresh(1, true, 0, t, || Desktop);
        guard.refresh(2, false, 0, at(24), || Fullscreen);
        assert_eq!(guard.mode, Fullscreen);
        guard.refresh(2, true, 0, at(240), || Desktop);
        assert_eq!(guard.mode, Fullscreen);
        guard.refresh(0, true, 0, at(480), || panic!());
        guard.refresh(2, false, 0, at(504), || Fullscreen);
        assert_eq!(guard.mode, Fullscreen);
        guard.refresh(1, false, 0, at(528), || Desktop);
        guard.refresh(1, true, 0, at(555), || Desktop);
        assert_eq!(guard.mode, Fullscreen);
        guard.refresh(1, true, 0, at(795), || Desktop);
        assert_eq!(guard.mode, Desktop);
    }

    #[test]
    fn opening_start_intentionally_skips_the_game_delay() {
        let mut guard = ForegroundGuard::default();
        let now = Instant::now();
        guard.refresh(10, true, 0, now, || ForegroundMode::Fullscreen);
        guard.refresh(11, false, 0, now, || ForegroundMode::Start);
        assert_eq!(guard.mode, ForegroundMode::Start);
    }

    #[test]
    fn start_is_accessible_and_games_can_be_overridden_explicitly() {
        use ForegroundMode::*;
        assert!(!should_suspend(Start, false, false, false));
        assert!(should_suspend(Start, true, false, false));
        assert!(should_suspend(Fullscreen, false, false, false));
        assert!(!should_suspend(Fullscreen, false, false, true));
        assert!(should_suspend(Fullscreen, false, true, false));
        assert!(!should_suspend(Desktop, false, true, false));
        assert!(!should_suspend(Fullscreen, false, true, true));
    }
}
