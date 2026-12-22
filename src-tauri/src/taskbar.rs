use crate::logger;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};

static TASKBAR_HIDDEN_BY_US: AtomicBool = AtomicBool::new(false);
/// Estado original del AppBar de Windows antes de que GrowthDock lo modifique (-1 = no capturado aún)
static ORIGINAL_APPBAR_STATE: AtomicIsize = AtomicIsize::new(-1);
/// ID del hilo dedicado de SetWinEventHook (0 = sin hook activo)
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
/// Contadores de diagnóstico y protección anti-bucle en el hook de WinEvent
static HOOK_INTERCEPT_COUNT: AtomicU64 = AtomicU64::new(0);
static LAST_BURST_WINDOW_SEC: AtomicU64 = AtomicU64::new(0);
static BURST_COUNT_IN_SEC: AtomicU32 = AtomicU32::new(0);

/// Intenta restaurar la barra de Windows al finalizar normalmente.
pub struct TaskbarGuard;

impl Drop for TaskbarGuard {
    fn drop(&mut self) {
        restore_taskbar_if_hidden();
    }
}

pub fn is_taskbar_hidden() -> bool {
    TASKBAR_HIDDEN_BY_US.load(Ordering::SeqCst)
}

// Cada ciclo de ocultación debe guardar la preferencia que Windows tenía en ese momento.
fn take_original_state(saved: &AtomicIsize, fallback: usize) -> usize {
    usize::try_from(saved.swap(-1, Ordering::SeqCst)).unwrap_or(fallback)
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
unsafe fn find_primary_taskbar() -> windows_sys::Win32::Foundation::HWND {
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
    let primary_class = to_wide("Shell_TrayWnd");
    FindWindowW(primary_class.as_ptr(), std::ptr::null())
}

#[cfg(windows)]
unsafe fn find_secondary_taskbars() -> Vec<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowExW;
    let secondary_class = to_wide("Shell_SecondaryTrayWnd");
    let mut list = Vec::new();
    let mut prev = std::ptr::null_mut();
    loop {
        let sec = FindWindowExW(
            std::ptr::null_mut(),
            prev,
            secondary_class.as_ptr(),
            std::ptr::null(),
        );
        if sec.is_null() {
            break;
        }
        list.push(sec);
        prev = sec;
    }
    list
}

#[cfg(windows)]
unsafe fn is_taskbar_class(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW;

    let mut buf = [0u16; 32];
    let len = GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if len <= 0 {
        return false;
    }
    let slice = &buf[..len as usize];
    const PRIMARY: &[u16] = &[
        b'S' as u16,
        b'h' as u16,
        b'e' as u16,
        b'l' as u16,
        b'l' as u16,
        b'_' as u16,
        b'T' as u16,
        b'r' as u16,
        b'a' as u16,
        b'y' as u16,
        b'W' as u16,
        b'n' as u16,
        b'd' as u16,
    ];
    const SECONDARY: &[u16] = &[
        b'S' as u16,
        b'h' as u16,
        b'e' as u16,
        b'l' as u16,
        b'l' as u16,
        b'_' as u16,
        b'S' as u16,
        b'e' as u16,
        b'c' as u16,
        b'o' as u16,
        b'n' as u16,
        b'd' as u16,
        b'a' as u16,
        b'r' as u16,
        b'y' as u16,
        b'T' as u16,
        b'r' as u16,
        b'a' as u16,
        b'y' as u16,
        b'W' as u16,
        b'n' as u16,
        b'd' as u16,
    ];
    slice == PRIMARY || slice == SECONDARY
}

#[cfg(windows)]
unsafe fn set_taskbar_windows_visibility(show: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOW,
    };

    let cmd = if show { SW_SHOW } else { SW_HIDE };
    let primary = find_primary_taskbar();
    if !primary.is_null() && (IsWindowVisible(primary) != 0) != show {
        ShowWindow(primary, cmd);
    }

    for sec in find_secondary_taskbars() {
        if (IsWindowVisible(sec) != 0) != show {
            ShowWindow(sec, cmd);
        }
    }
}

#[cfg(windows)]
unsafe fn get_appbar_state(hwnd: windows_sys::Win32::Foundation::HWND) -> usize {
    use windows_sys::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, APPBARDATA};

    let mut abd: APPBARDATA = std::mem::zeroed();
    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
    abd.hWnd = hwnd;
    SHAppBarMessage(ABM_GETSTATE, &mut abd)
}

#[cfg(windows)]
unsafe fn set_appbar_state(hwnd: windows_sys::Win32::Foundation::HWND, state: usize) -> usize {
    use windows_sys::Win32::UI::Shell::{SHAppBarMessage, ABM_SETSTATE, APPBARDATA};

    let mut abd: APPBARDATA = std::mem::zeroed();
    abd.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
    abd.hWnd = hwnd;
    abd.lParam = state as isize;
    SHAppBarMessage(ABM_SETSTATE, &mut abd)
}

#[cfg(windows)]
unsafe fn format_work_area() -> String {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SystemParametersInfoW, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
    };

    let sw = GetSystemMetrics(SM_CXSCREEN);
    let sh = GetSystemMetrics(SM_CYSCREEN);
    let mut r: RECT = std::mem::zeroed();
    if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as *mut _, 0) != 0 {
        format!(
            "Pantalla={}x{}, WorkArea=({},{})-({},{})",
            sw, sh, r.left, r.top, r.right, r.bottom
        )
    } else {
        format!("Pantalla={}x{}, WorkArea=desconocido", sw, sh)
    }
}

#[cfg(windows)]
pub fn diagnostic_summary() -> String {
    use windows_sys::Win32::UI::Shell::ABS_AUTOHIDE;
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;

    unsafe {
        let primary = find_primary_taskbar();
        let wa = format_work_area();
        if primary.is_null() {
            return format!("Shell_TrayWnd=no encontrada | {wa}");
        }
        let st = get_appbar_state(primary);
        let vis = IsWindowVisible(primary) != 0;
        let auto_hide = (st & (ABS_AUTOHIDE as usize)) != 0;
        let hook_tid = HOOK_THREAD_ID.load(Ordering::SeqCst);
        let intercepts = HOOK_INTERCEPT_COUNT.load(Ordering::SeqCst);
        format!(
            "OcultaPorGrowthDock={} | Shell_TrayWnd visible={} | WinAutoHide={} (state={}) | WinEventHook={} (intercepciones={}) | {}",
            is_taskbar_hidden(),
            vis,
            auto_hide,
            st,
            if hook_tid != 0 { "ACTIVO" } else { "OFF" },
            intercepts,
            wa
        )
    }
}

#[cfg(not(windows))]
pub fn diagnostic_summary() -> String {
    format!("OcultaPorGrowthDock={}", is_taskbar_hidden())
}

/// Callback 100% dirigido por eventos (0% CPU en reposo, estilo ButteryTaskbar2 / Seelen UI):
/// cuando Windows 11 intenta re-mostrar Shell_TrayWnd o deslizarla al pasar el mouse por el borde,
/// la vuelve a ocultar al instante SIN tocar SPI_SETWORKAREA ni provocar lag.
#[cfg(windows)]
unsafe extern "system" fn win_event_callback(
    _hook: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK,
    event: u32,
    hwnd: windows_sys::Win32::Foundation::HWND,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsWindowVisible, ShowWindow, OBJID_WINDOW, SW_HIDE,
    };

    if !TASKBAR_HIDDEN_BY_US.load(Ordering::Relaxed) {
        return;
    }
    // Solo eventos de la ventana raíz (ignorar hijos XAML internos de explorer.exe)
    if hwnd.is_null() || id_object != OBJID_WINDOW || id_child != 0 {
        return;
    }
    if !is_taskbar_class(hwnd) {
        return;
    }
    if IsWindowVisible(hwnd) == 0 {
        return;
    }

    // Protección anti-bucle: máximo 15 ocultamientos por segundo
    let now_sec = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let prev_sec = LAST_BURST_WINDOW_SEC.swap(now_sec, Ordering::Relaxed);
    let count = if prev_sec == now_sec {
        BURST_COUNT_IN_SEC.fetch_add(1, Ordering::Relaxed) + 1
    } else {
        BURST_COUNT_IN_SEC.store(1, Ordering::Relaxed);
        1
    };
    if count > 15 {
        if count == 16 {
            logger::warn(
                "taskbar",
                "Protección anti-bucle activada: explorer.exe disparó >15 eventos/s en Shell_TrayWnd",
            );
        }
        return;
    }

    ShowWindow(hwnd, SW_HIDE);
    let total = HOOK_INTERCEPT_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
    if total <= 5 || total.is_multiple_of(25) {
        logger::info(
            "taskbar",
            format!(
                "WinEventHook interceptó intento de reaparición (event=0x{event:X}, hwnd={hwnd:?}, total={total})"
            ),
        );
    }
}

#[cfg(windows)]
fn start_taskbar_event_hook(explorer_pid: u32) {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, TranslateMessage, EVENT_OBJECT_LOCATIONCHANGE,
        EVENT_OBJECT_SHOW, MSG, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    };

    // Si ya hay un hook corriendo, detenerlo primero para re-vincular al PID actual de explorer.exe
    stop_taskbar_event_hook();

    std::thread::spawn(move || unsafe {
        let tid = GetCurrentThreadId();
        HOOK_THREAD_ID.store(tid, Ordering::SeqCst);

        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hook_show = SetWinEventHook(
            EVENT_OBJECT_SHOW,
            EVENT_OBJECT_SHOW,
            std::ptr::null_mut(),
            Some(win_event_callback),
            explorer_pid,
            0,
            flags,
        );
        let hook_loc = SetWinEventHook(
            EVENT_OBJECT_LOCATIONCHANGE,
            EVENT_OBJECT_LOCATIONCHANGE,
            std::ptr::null_mut(),
            Some(win_event_callback),
            explorer_pid,
            0,
            flags,
        );

        logger::info(
            "taskbar",
            format!(
                "SetWinEventHook iniciado (tid={tid}, explorer_pid={explorer_pid}, show={:?}, loc={:?})",
                hook_show, hook_loc
            ),
        );

        // Si mientras arrancábamos el usuario canceló, salir inmediatamente
        if !TASKBAR_HIDDEN_BY_US.load(Ordering::SeqCst) {
            if !hook_show.is_null() {
                UnhookWinEvent(hook_show);
            }
            if !hook_loc.is_null() {
                UnhookWinEvent(hook_loc);
            }
            HOOK_THREAD_ID
                .compare_exchange(tid, 0, Ordering::SeqCst, Ordering::SeqCst)
                .ok();
            return;
        }

        // Bucle bloqueante de mensajes Win32: 0.00% CPU mientras no haya eventos en explorer.exe
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !hook_show.is_null() {
            UnhookWinEvent(hook_show);
        }
        if !hook_loc.is_null() {
            UnhookWinEvent(hook_loc);
        }
        HOOK_THREAD_ID
            .compare_exchange(tid, 0, Ordering::SeqCst, Ordering::SeqCst)
            .ok();
        logger::info(
            "taskbar",
            format!("SetWinEventHook detenido limpiamente (tid={tid})"),
        );
    });
}

#[cfg(windows)]
fn stop_taskbar_event_hook() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};

    let tid = HOOK_THREAD_ID.swap(0, Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(windows)]
pub fn set_taskbar_hidden(hide: bool) -> Result<bool, String> {
    use windows_sys::Win32::UI::Shell::ABS_AUTOHIDE;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;

    unsafe {
        let primary = find_primary_taskbar();
        if primary.is_null() {
            logger::warn(
                "taskbar",
                format!("set_taskbar_hidden({hide}): Shell_TrayWnd no encontrada"),
            );
            TASKBAR_HIDDEN_BY_US.store(hide, Ordering::SeqCst);
            return Ok(hide);
        }

        let current_state = get_appbar_state(primary);
        let mut explorer_pid: u32 = 0;
        GetWindowThreadProcessId(primary, &mut explorer_pid);

        if hide {
            let _ = ORIGINAL_APPBAR_STATE.compare_exchange(
                -1,
                current_state as isize,
                Ordering::SeqCst,
                Ordering::SeqCst,
            );

            logger::info(
                "taskbar",
                format!(
                    "Ocultando barra Windows 11 (hwnd={primary:?}, explorer_pid={explorer_pid}, state_inicial={current_state}, {})",
                    format_work_area()
                ),
            );

            // 1) Activar la función nativa de Windows (ABS_AUTOHIDE) UNA SOLA VEZ:
            //    Windows 11 expande por sí solo el Work Area al 100% en todos los monitores
            //    sin pelear con explorer.exe ni provocar lag con SPI_SETWORKAREA.
            let target_state = current_state | (ABS_AUTOHIDE as usize);
            let abm_ret = set_appbar_state(primary, target_state);
            std::thread::sleep(std::time::Duration::from_millis(160));

            // 2) Ocultar Shell_TrayWnd y Shell_SecondaryTrayWnd (quita la línea de 2px)
            TASKBAR_HIDDEN_BY_US.store(true, Ordering::SeqCst);
            set_taskbar_windows_visibility(false);

            // 3) Activar hook Win32 dirigido por eventos (0% CPU): bloquea cualquier intento
            //    de explorer.exe de re-mostrar la barra al pasar el cursor por el borde del dock.
            if explorer_pid != 0 {
                start_taskbar_event_hook(explorer_pid);
            } else {
                logger::warn(
                    "taskbar",
                    "No se pudo obtener PID de explorer.exe para SetWinEventHook",
                );
            }

            logger::info(
                "taskbar",
                format!(
                    "Barra ocultada (ABM_SETSTATE ret={abm_ret}, state_final={}, {})",
                    get_appbar_state(primary),
                    format_work_area()
                ),
            );
        } else {
            logger::info(
                "taskbar",
                "Restaurando barra de tareas de Windows por solicitud del usuario",
            );
            // 1) Desactivar hook ANTES de mostrar la barra
            TASKBAR_HIDDEN_BY_US.store(false, Ordering::SeqCst);
            stop_taskbar_event_hook();

            // 2) Respetar la preferencia de autoocultación anterior del usuario.
            set_taskbar_windows_visibility(true);
            let target_state = take_original_state(
                &ORIGINAL_APPBAR_STATE,
                current_state & !(ABS_AUTOHIDE as usize),
            );
            let abm_ret = set_appbar_state(primary, target_state);
            std::thread::sleep(std::time::Duration::from_millis(120));

            logger::info(
                "taskbar",
                format!(
                    "Barra restaurada (ABM_SETSTATE ret={abm_ret}, state_final={}, {})",
                    get_appbar_state(primary),
                    format_work_area()
                ),
            );
        }
    }

    Ok(hide)
}

#[cfg(not(windows))]
pub fn set_taskbar_hidden(hide: bool) -> Result<bool, String> {
    TASKBAR_HIDDEN_BY_US.store(hide, Ordering::SeqCst);
    Ok(hide)
}

// Tras un cierre forzado, la barra puede seguir con SW_HIDE sin que exista
// ya el proceso que la ocultó. Mostrarla sin modificar la preferencia de Windows.
#[cfg(windows)]
pub fn recover_hidden_taskbar() {
    use windows_sys::Win32::UI::Shell::ABS_AUTOHIDE;
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    unsafe {
        let primary = find_primary_taskbar();
        if !primary.is_null()
            && IsWindowVisible(primary) == 0
            && get_appbar_state(primary) & ABS_AUTOHIDE as usize != 0
        {
            set_taskbar_windows_visibility(true);
        }
    }
}

#[cfg(windows)]
pub fn restore_taskbar_if_hidden() {
    if !TASKBAR_HIDDEN_BY_US.swap(false, Ordering::SeqCst) {
        return;
    }

    stop_taskbar_event_hook();

    unsafe {
        set_taskbar_windows_visibility(true);
        let primary = find_primary_taskbar();
        if !primary.is_null() {
            let restore_state =
                take_original_state(&ORIGINAL_APPBAR_STATE, get_appbar_state(primary));
            set_appbar_state(primary, restore_state);
            logger::info(
                "taskbar",
                format!("Restauración automática al salir completada (state={restore_state})"),
            );
        }
    }
}

#[cfg(not(windows))]
pub fn restore_taskbar_if_hidden() {
    if TASKBAR_HIDDEN_BY_US.swap(false, Ordering::SeqCst) {
        let _ = set_taskbar_hidden(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taskbar_restoration_consumes_only_the_current_snapshot() {
        let saved = AtomicIsize::new(3);
        assert_eq!(take_original_state(&saved, 2), 3);
        assert_eq!(take_original_state(&saved, 2), 2);
        saved.store(0, Ordering::SeqCst);
        assert_eq!(take_original_state(&saved, 3), 0);
    }
}
