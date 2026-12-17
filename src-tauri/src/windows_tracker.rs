use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Controla si el muestreador de GPU en segundo plano debe ejecutarse (solo cuando el widget GPU está visible).
static GPU_SAMPLER_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_gpu_sampler_enabled(enabled: bool) {
    GPU_SAMPLER_ENABLED.store(enabled, Ordering::Relaxed);
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ForegroundMode {
    #[default]
    Desktop,
    Start,
    Fullscreen,
}

pub fn is_fullscreen_app_active() -> bool {
    foreground_mode() == ForegroundMode::Fullscreen
}

fn is_start_surface(name: &str) -> bool {
    matches!(
        name,
        "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "searchapp.exe"
            | "shellexperiencehost.exe"
            | "searchui.exe"
    )
}

#[cfg(windows)]
pub fn foreground_mode() -> ForegroundMode {
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
        GetWindowThreadProcessId, IsZoomed, GWL_STYLE, WS_CAPTION, WS_THICKFRAME,
    };
    use ForegroundMode::{Desktop, Fullscreen, Start};

    #[link(name = "shell32")]
    extern "system" {
        fn SHQueryUserNotificationState(pquns: *mut i32) -> i32;
    }

    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_null() {
            return Desktop;
        }
        let mut fg_pid: u32 = 0;
        GetWindowThreadProcessId(fg, &mut fg_pid);
        if fg_pid == 0 || fg_pid == std::process::id() {
            return Desktop;
        }

        let mut cls_buf = [0u16; 64];
        let len = GetClassNameW(fg, cls_buf.as_mut_ptr(), cls_buf.len() as i32);
        let class = String::from_utf16_lossy(&cls_buf[..len.max(0) as usize]);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return Desktop;
        }
        // Inicio y Buscar pueden cubrir el monitor o heredar temporalmente el estado
        // de presentación del programa anterior. Resolverlos antes de consultar al shell.
        let path = query_process_exe_path(fg_pid);
        let exe = path
            .as_deref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if is_start_surface(&exe) {
            return Start;
        }
        if is_session_editor(&exe)
            || matches!(
                exe.as_str(),
                "code.exe"
                    | "code - insiders.exe"
                    | "cursor.exe"
                    | "explorer.exe"
                    | "windowsterminal.exe"
            )
        {
            return Desktop;
        }
        let mut quns = 0;
        if SHQueryUserNotificationState(&mut quns) == 0 && matches!(quns, 3 | 4) {
            return Fullscreen;
        }
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        if IsZoomed(fg) != 0 || (style & WS_CAPTION) == WS_CAPTION || (style & WS_THICKFRAME) != 0 {
            return Desktop;
        }

        let mut wr = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(fg, &mut wr) == 0 {
            return Desktop;
        }
        let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        if hmon.is_null() {
            return Desktop;
        }
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut mi) == 0 {
            return Desktop;
        }
        let mr = mi.rcMonitor;

        if wr.left <= mr.left + 2
            && wr.top <= mr.top + 2
            && wr.right >= mr.right - 2
            && wr.bottom >= mr.bottom - 2
        {
            Fullscreen
        } else {
            Desktop
        }
    }
}

#[cfg(not(windows))]
pub fn foreground_mode() -> ForegroundMode {
    ForegroundMode::Desktop
}

/// Guarda el último HWND de primer plano que NO pertenece a GrowthDock,
/// para que hacer clic en la app activa desde el dock la minimice limpiamente
/// (igual que macOS Dock / barra de tareas) en lugar de perder el foco ante GrowthDock.
static LAST_EXTERNAL_FOREGROUND: AtomicIsize = AtomicIsize::new(0);

#[cfg(windows)]
pub fn record_external_foreground() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid != 0 && pid != std::process::id() {
            LAST_EXTERNAL_FOREGROUND.store(fg as isize, Ordering::Relaxed);
        }
    }
}

#[cfg(not(windows))]
pub fn record_external_foreground() {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningWindow {
    pub hwnd: isize,
    pub pid: u32,
    pub owner_pid: u32,
    pub title: String,
    pub exe_path: String,
    pub exe_name: String,
    pub is_minimized: bool,
    pub is_foreground: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskMetric {
    pub drive: String,
    pub used_pct: u32,
    pub free_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMetrics {
    pub memory_load_pct: u32,
    pub used_gb: f64,
    pub total_gb: f64,
    pub cpu_load_pct: u32,
    pub gpu_load_pct: Option<u32>,
    pub gpu_name: Option<String>,
    pub disk_load_pct: u32,
    pub disk_free_gb: f64,
    pub disk_total_gb: f64,
    pub disk_drive: String,
    pub disks: Vec<DiskMetric>,
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn query_process_exe_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid == 0 {
        return None;
    }
    unsafe {
        let proc_handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_handle.is_null() {
            return None;
        }
        let mut path_buf = vec![0u16; 1024];
        let mut size = path_buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_handle, 0, path_buf.as_mut_ptr(), &mut size);
        CloseHandle(proc_handle);
        if ok != 0 && size > 0 {
            Some(String::from_utf16_lossy(&path_buf[..size as usize]))
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn is_window_cloaked(hwnd: windows_sys::Win32::Foundation::HWND) -> bool {
    use std::ffi::c_void;
    const DWMWA_CLOAKED: u32 = 14;

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmGetWindowAttribute(
            hwnd: windows_sys::Win32::Foundation::HWND,
            dw_attribute: u32,
            pv_attribute: *mut c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    let mut cloaked: u32 = 0;
    unsafe {
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        hr == 0 && cloaked != 0
    }
}

#[cfg(windows)]
fn resolve_uwp_child_process(
    parent_hwnd: windows_sys::Win32::Foundation::HWND,
    host_pid: u32,
) -> Option<(u32, String)> {
    use windows_sys::Win32::Foundation::{BOOL, FALSE, HWND, LPARAM, TRUE};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumChildWindows, GetWindowThreadProcessId};

    struct ChildCtx {
        host_pid: u32,
        found: Option<(u32, String)>,
    }

    unsafe extern "system" fn child_cb(child: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut ChildCtx);
        let mut cpid: u32 = 0;
        GetWindowThreadProcessId(child, &mut cpid);
        if cpid != 0 && cpid != ctx.host_pid {
            if let Some(path) = query_process_exe_path(cpid) {
                let low = path.to_ascii_lowercase();
                if !low.ends_with("applicationframehost.exe") {
                    ctx.found = Some((cpid, path));
                    return FALSE;
                }
            }
        }
        TRUE
    }

    let mut ctx = ChildCtx {
        host_pid,
        found: None,
    };
    unsafe {
        EnumChildWindows(
            parent_hwnd,
            Some(child_cb),
            (&mut ctx as *mut ChildCtx) as LPARAM,
        );
    }
    ctx.found
}

fn is_session_editor(exe_name: &str) -> bool {
    matches!(
        exe_name.to_ascii_lowercase().as_str(),
        "antigravity.exe" | "antigravity ide.exe" | "windsurf.exe"
    )
}

#[cfg(windows)]
pub fn list_running_windows() -> Vec<RunningWindow> {
    use std::path::Path;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, TRUE};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowTextLengthW,
        GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, GW_OWNER,
        WS_EX_TOOLWINDOW,
    };

    struct CollectCtx {
        windows: Vec<RunningWindow>,
        effective_foreground: HWND,
        own_pid: u32,
        processes: Option<std::collections::HashMap<u32, (String, u32)>>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut CollectCtx);

        if IsWindowVisible(hwnd) == 0 {
            return TRUE;
        }

        // Ignorar ventanas UWP suspendidas o de otros escritorios virtuales (DWMWA_CLOAKED)
        if is_window_cloaked(hwnd) {
            return TRUE;
        }

        // Ignorar ventanas secundarias/popups y ventanas de herramientas
        if !GetWindow(hwnd, GW_OWNER).is_null() {
            return TRUE;
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW) != 0 {
            return TRUE;
        }

        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return TRUE;
        }

        let mut title_buf = vec![0u16; (title_len as usize) + 1];
        let copied = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        if copied <= 0 {
            return TRUE;
        }
        let title = String::from_utf16_lossy(&title_buf[..copied as usize]);
        if title.trim().is_empty()
            || title == "Program Manager"
            || title == "Windows Input Experience"
        {
            return TRUE;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == ctx.own_pid {
            return TRUE;
        }

        let owner_pid = pid;
        let mut exe_path = query_process_exe_path(pid).unwrap_or_default();
        let mut exe_name = if exe_path.is_empty() {
            // Si Windows no entrega la ruta, el HWND aún sirve para cambiar de sesión.
            // Confirmar el nombre por PID, nunca por el texto del título ni como ruta para lanzar.
            let processes = ctx
                .processes
                .get_or_insert_with(crate::dev_ports::snapshot_process_map);
            let Some((name, _)) = processes.get(&pid) else {
                return TRUE;
            };
            if !is_session_editor(name) {
                return TRUE;
            }
            name.clone()
        } else {
            Path::new(&exe_path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| title.clone())
        };

        let mut lower = exe_name.to_ascii_lowercase();

        // En Windows 10/11, las apps UWP / Microsoft Store (WhatsApp, Calculadora, Configuración, etc.)
        // se alojan en ApplicationFrameHost.exe: resolver al proceso CoreWindow real para icono y fusión exactos.
        if lower == "applicationframehost.exe" {
            if let Some((real_pid, real_path)) = resolve_uwp_child_process(hwnd, pid) {
                pid = real_pid;
                exe_path = real_path;
                exe_name = Path::new(&exe_path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| title.clone());
                lower = exe_name.to_ascii_lowercase();
            } else {
                // Marco UWP fantasma sin app activa adentro
                return TRUE;
            }
        }

        if matches!(
            lower.as_str(),
            "textinputhost.exe"
                | "shellexperiencehost.exe"
                | "searchhost.exe"
                | "startmenuexperiencehost.exe"
                | "lockapp.exe"
        ) {
            return TRUE;
        }

        ctx.windows.push(RunningWindow {
            hwnd: hwnd as isize,
            pid,
            owner_pid,
            title,
            exe_path,
            exe_name,
            is_minimized: IsIconic(hwnd) != 0,
            is_foreground: hwnd == ctx.effective_foreground,
        });

        TRUE
    }

    let fg_now = unsafe { GetForegroundWindow() };
    let own_pid = std::process::id();
    let effective_foreground = unsafe {
        if fg_now.is_null() {
            LAST_EXTERNAL_FOREGROUND.load(Ordering::Relaxed) as HWND
        } else {
            let mut fg_pid: u32 = 0;
            GetWindowThreadProcessId(fg_now, &mut fg_pid);
            if fg_pid == own_pid {
                LAST_EXTERNAL_FOREGROUND.load(Ordering::Relaxed) as HWND
            } else {
                LAST_EXTERNAL_FOREGROUND.store(fg_now as isize, Ordering::Relaxed);
                fg_now
            }
        }
    };

    let mut ctx = CollectCtx {
        windows: Vec::new(),
        effective_foreground,
        own_pid,
        processes: None,
    };

    unsafe {
        EnumWindows(Some(enum_cb), (&mut ctx as *mut CollectCtx) as LPARAM);
    }

    ctx.windows
}

#[cfg(not(windows))]
pub fn list_running_windows() -> Vec<RunningWindow> {
    Vec::new()
}

/// El PID debe ser el del HWND (puede ser el anfitrión de una app UWP).
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowTarget {
    hwnd: isize,
    owner_pid: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum WindowAction {
    Activate,
    Restore,
    Minimize,
}

fn window_action(toggle: bool, active: bool, minimized: bool) -> WindowAction {
    if minimized {
        WindowAction::Restore
    } else if toggle && active {
        WindowAction::Minimize
    } else {
        WindowAction::Activate
    }
}

fn select_session(windows: &[WindowTarget], active: isize) -> Option<WindowTarget> {
    // Al entrar desde otra aplicación, conservar la primera ventana del grupo.
    // EnumWindows cambia el orden al activar una ventana. Recorrer los HWND en
    // orden estable impide que tres o más sesiones alternen solo entre las dos últimas.
    if !windows.iter().any(|w| w.hwnd == active) {
        return windows.first().copied();
    }
    windows
        .iter()
        .min_by_key(|w| (w.hwnd <= active, w.hwnd))
        .copied()
}

#[cfg(any(windows, test))]
fn activation_error(minimized: bool, accepted: bool) -> &'static str {
    match (minimized, accepted) {
        (true, _) => "La ventana sigue minimizada. Prueba a restaurarla con Alt+Tab.",
        (false, false) => "Windows rechazó el cambio de foco. Prueba con Alt+Tab.",
        (false, true) => "La ventana no conservó el foco. Comprueba si hay un diálogo abierto.",
    }
}

#[cfg(windows)]
pub fn focus_window(mut windows: Vec<WindowTarget>, toggle: bool) -> Result<(), String> {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowThreadProcessId,
        IsIconic, IsWindow, IsWindowVisible, SetForegroundWindow, ShowWindowAsync, GA_ROOTOWNER,
        GWL_STYLE, GW_ENABLEDPOPUP, SW_MINIMIZE, SW_RESTORE, WS_DISABLED,
    };

    let single_toggle = toggle && windows.len() == 1;
    let valid = |w: &WindowTarget| unsafe {
        let hwnd = w.hwnd as HWND;
        let mut pid = 0;
        !hwnd.is_null()
            && IsWindow(hwnd) != 0
            && GetWindowThreadProcessId(hwnd, &mut pid) != 0
            && pid == w.owner_pid
            && pid != std::process::id()
            && IsWindowVisible(hwnd) != 0
            && !is_window_cloaked(hwnd)
    };
    windows.retain(valid);

    unsafe {
        let fg = GetForegroundWindow();
        let mut fg_pid = 0;
        if !fg.is_null() {
            GetWindowThreadProcessId(fg, &mut fg_pid);
        }
        let active = if fg_pid == std::process::id() {
            LAST_EXTERNAL_FOREGROUND.load(Ordering::Relaxed)
        } else {
            fg as isize
        };
        let selected = select_session(&windows, active)
            .ok_or("La sesión ya no está disponible en este escritorio.")?;
        let hwnd = selected.hwnd as HWND;
        let action = window_action(single_toggle, selected.hwnd == active, IsIconic(hwnd) != 0);
        if action == WindowAction::Minimize {
            if ShowWindowAsync(hwnd, SW_MINIMIZE) == 0 {
                return Err("Windows no pudo minimizar la ventana.".into());
            }
            let _ = LAST_EXTERNAL_FOREGROUND.compare_exchange(
                selected.hwnd,
                0,
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
            return Ok(());
        }

        // Un editor ocupado puede tardar en procesar la restauración. No acoplar
        // su cola de mensajes a la del dock ni cambiar el tamaño de una ventana maximizada.
        if action == WindowAction::Restore && ShowWindowAsync(hwnd, SW_RESTORE) == 0 {
            return Err("Windows no pudo restaurar la sesión.".into());
        }
        // Restaurar una ventana de Electron y darle el foco son operaciones distintas.
        // Iniciar el plazo de confirmación cuando deja de estar minimizada.
        let restore_until = Instant::now() + Duration::from_millis(1200);
        let mut requested_at = None;
        let mut attempts = 0;
        let mut accepted = false;
        loop {
            let now = Instant::now();
            let current = GetForegroundWindow();
            let minimized = IsIconic(hwnd) != 0;
            let disabled = GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_DISABLED != 0;
            if !minimized {
                // Una ventana auxiliar de Electron puede compartir propietario. Solo un
                // diálogo visible que bloquea la ventana elegida puede representar su foco.
                let target = if disabled {
                    let popup = GetWindow(hwnd, GW_ENABLEDPOPUP);
                    if popup.is_null()
                        || popup == hwnd
                        || GetAncestor(popup, GA_ROOTOWNER) != hwnd
                        || IsWindowVisible(popup) == 0
                        || is_window_cloaked(popup)
                    {
                        return Err("La sesión está bloqueada por un diálogo pendiente.".into());
                    }
                    popup
                } else {
                    hwnd
                };
                if current == target {
                    if !valid(&selected) {
                        return Err("La sesión cambió durante la activación.".into());
                    }
                    LAST_EXTERNAL_FOREGROUND.store(selected.hwnd, Ordering::Relaxed);
                    return Ok(());
                }
                // Reintentar como máximo una vez si el foco sigue donde comenzó.
                // No recuperarlo si el usuario ya pasó a una tercera ventana.
                let first = *requested_at.get_or_insert(now);
                if attempts == 0
                    || (attempts == 1
                        && current == fg
                        && now.duration_since(first) >= Duration::from_millis(90))
                {
                    if !valid(&selected) {
                        return Err("La sesión se cerró antes de poder activarla.".into());
                    }
                    attempts += 1;
                    accepted |= SetForegroundWindow(target) != 0;
                }
            }
            let expired = requested_at.map_or(now >= restore_until, |first| {
                now.duration_since(first) >= Duration::from_millis(500)
            });
            if expired {
                let message = activation_error(minimized, accepted);
                crate::logger::warn(
                    "windows",
                    format!(
                        "Activación sin confirmar: hwnd={}, pid={}, acción={action:?}, intentos={attempts}, aceptada={accepted}, minimizada={minimized}, bloqueada={disabled}, foco={}",
                        selected.hwnd, selected.owner_pid, current as isize
                    ),
                );
                return Err(message.into());
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }
}

#[cfg(not(windows))]
pub fn focus_window(_windows: Vec<WindowTarget>, _toggle: bool) -> Result<(), String> {
    Err("Activación de ventanas disponible solo en Windows.".into())
}

#[cfg(windows)]
pub fn close_window(hwnd_val: isize) -> Result<(), String> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

    let hwnd = hwnd_val as HWND;
    if hwnd.is_null() {
        return Err("Handle de ventana inválido".to_string());
    }
    unsafe {
        if PostMessageW(hwnd, WM_CLOSE, 0, 0) == 0 {
            return Err("No se pudo enviar cierre a la ventana".to_string());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn close_window(_hwnd_val: isize) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
pub fn launch_target(target: &str, args: Option<&str>) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("Destino vacío".to_string());
    }

    let verb = to_wide("open");
    let file = to_wide(trimmed);
    let params = args
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        .map(to_wide);

    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params
                .as_ref()
                .map(|p| p.as_ptr())
                .unwrap_or(std::ptr::null()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    if (res as isize) <= 32 {
        return Err(format!(
            "No se pudo abrir '{}' (código ShellExecute: {})",
            trimmed, res as isize
        ));
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn launch_target(_target: &str, _args: Option<&str>) -> Result<(), String> {
    Ok(())
}

static PREV_CPU_TIMES: OnceLock<Mutex<Option<(u64, u64, u64)>>> = OnceLock::new();
static CACHED_GPU_METRICS: OnceLock<Mutex<(Option<u32>, Option<String>)>> = OnceLock::new();

#[cfg(windows)]
fn filetime_to_u64(ft: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

#[cfg(windows)]
fn read_cpu_load_pct() -> u32 {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;

    let mut idle = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut kernel = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut user = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };

    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    if ok == 0 {
        return 0;
    }

    let idle_u = filetime_to_u64(idle);
    let kernel_u = filetime_to_u64(kernel);
    let user_u = filetime_to_u64(user);

    let cell = PREV_CPU_TIMES.get_or_init(|| Mutex::new(None));
    let Ok(mut prev) = cell.lock() else {
        return 0;
    };

    let pct = if let Some((p_idle, p_kernel, p_user)) = *prev {
        let d_idle = idle_u.saturating_sub(p_idle);
        let d_kernel = kernel_u.saturating_sub(p_kernel);
        let d_user = user_u.saturating_sub(p_user);
        let total = d_kernel.saturating_add(d_user);
        if total > 0 {
            let busy = total.saturating_sub(d_idle);
            ((busy * 100) / total).min(100) as u32
        } else {
            0
        }
    } else {
        0
    };

    *prev = Some((idle_u, kernel_u, user_u));
    pct
}

#[cfg(windows)]
fn read_single_disk(drive_letter: &str) -> Option<DiskMetric> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    let clean = drive_letter.trim().trim_end_matches('\\');
    let root = format!("{clean}\\");
    let wide = to_wide(&root);

    let mut free_avail = 0u64;
    let mut total_bytes = 0u64;
    let mut total_free = 0u64;

    let ok = unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };

    if ok != 0 && total_bytes > 0 {
        let gb = 1024.0 * 1024.0 * 1024.0;
        let total_gb = total_bytes as f64 / gb;
        let free_gb = total_free as f64 / gb;
        let used_pct = (((total_bytes.saturating_sub(total_free)) as f64 / total_bytes as f64)
            * 100.0)
            .round()
            .clamp(0.0, 100.0) as u32;
        return Some(DiskMetric {
            drive: clean.to_ascii_uppercase(),
            used_pct,
            free_gb: (free_gb * 10.0).round() / 10.0,
            total_gb: (total_gb * 10.0).round() / 10.0,
        });
    }

    None
}

#[cfg(windows)]
pub fn list_all_disks() -> Vec<DiskMetric> {
    use windows_sys::Win32::Storage::FileSystem::GetLogicalDrives;

    let mask = unsafe { GetLogicalDrives() };
    let mut disks = Vec::new();
    for bit in 0..26u32 {
        if (mask & (1 << bit)) != 0 {
            let letter = (b'A' + bit as u8) as char;
            let drive = format!("{letter}:");
            if let Some(metric) = read_single_disk(&drive) {
                disks.push(metric);
            }
        }
    }
    disks
}

#[cfg(not(windows))]
pub fn list_all_disks() -> Vec<DiskMetric> {
    Vec::new()
}

/// Muestreador nativo de uso GPU 3D usando `pdh.dll` de Windows (NVIDIA / AMD / Intel):
/// ZERO subprocesos (sin PowerShell, sin nvidia-smi, sin conhost, 0 parpadeos de terminal)
/// y se pausa automáticamente durante juegos en pantalla completa o cuando el dock está oculto.
#[cfg(windows)]
pub fn spawn_gpu_sampler() {
    use std::ffi::c_void;

    type PdhHQuery = *mut c_void;
    type PdhHCounter = *mut c_void;

    const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
    const PDH_MORE_DATA: i32 = 0x8000_07D2u32 as i32;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct PdhFmtCounterValue {
        c_status: u32,
        double_value: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct PdhFmtCounterValueItemW {
        sz_name: *mut u16,
        fmt_value: PdhFmtCounterValue,
    }

    #[link(name = "pdh")]
    extern "system" {
        fn PdhOpenQueryW(data_source: *const u16, user_data: usize, query: *mut PdhHQuery) -> i32;
        fn PdhAddEnglishCounterW(
            query: PdhHQuery,
            full_counter_path: *const u16,
            user_data: usize,
            counter: *mut PdhHCounter,
        ) -> i32;
        fn PdhCollectQueryData(query: PdhHQuery) -> i32;
        fn PdhGetFormattedCounterArrayW(
            counter: PdhHCounter,
            format: u32,
            buffer_size: *mut u32,
            item_count: *mut u32,
            item_buffer: *mut PdhFmtCounterValueItemW,
        ) -> i32;
        fn PdhCloseQuery(query: PdhHQuery) -> i32;
    }

    std::thread::spawn(|| {
        let cell = CACHED_GPU_METRICS.get_or_init(|| Mutex::new((None, None)));
        let counter_path = to_wide(r"\GPU Engine(*engtype_3D)\Utilization Percentage");

        let mut query: PdhHQuery = std::ptr::null_mut();
        let mut counter: PdhHCounter = std::ptr::null_mut();
        let mut primed = false;

        loop {
            if !GPU_SAMPLER_ENABLED.load(Ordering::Relaxed)
                || is_fullscreen_app_active()
                || !crate::cursor_passthrough::is_dock_currently_visible()
            {
                std::thread::sleep(std::time::Duration::from_secs(3));
                continue;
            }

            unsafe {
                if query.is_null() {
                    if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 || query.is_null() {
                        std::thread::sleep(std::time::Duration::from_secs(15));
                        continue;
                    }
                    if PdhAddEnglishCounterW(query, counter_path.as_ptr(), 0, &mut counter) != 0
                        || counter.is_null()
                    {
                        PdhCloseQuery(query);
                        query = std::ptr::null_mut();
                        counter = std::ptr::null_mut();
                        std::thread::sleep(std::time::Duration::from_secs(30));
                        continue;
                    }
                    let _ = PdhCollectQueryData(query);
                    primed = false;
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    continue;
                }

                if PdhCollectQueryData(query) == 0 {
                    if !primed {
                        primed = true;
                        std::thread::sleep(std::time::Duration::from_secs(2));
                        continue;
                    }
                    let mut buf_size: u32 = 0;
                    let mut item_count: u32 = 0;
                    let status = PdhGetFormattedCounterArrayW(
                        counter,
                        PDH_FMT_DOUBLE,
                        &mut buf_size,
                        &mut item_count,
                        std::ptr::null_mut(),
                    );
                    if (status == PDH_MORE_DATA || status == 0) && buf_size > 0 && item_count > 0 {
                        let item_sz = std::mem::size_of::<PdhFmtCounterValueItemW>();
                        let alloc_len = (buf_size as usize).div_ceil(item_sz) + 1;
                        let mut items = vec![
                            PdhFmtCounterValueItemW {
                                sz_name: std::ptr::null_mut(),
                                fmt_value: PdhFmtCounterValue {
                                    c_status: 0,
                                    double_value: 0.0,
                                },
                            };
                            alloc_len
                        ];
                        if PdhGetFormattedCounterArrayW(
                            counter,
                            PDH_FMT_DOUBLE,
                            &mut buf_size,
                            &mut item_count,
                            items.as_mut_ptr(),
                        ) == 0
                        {
                            let mut sum = 0.0f64;
                            let count = (item_count as usize).min(items.len());
                            for item in &items[..count] {
                                if item.fmt_value.c_status == 0
                                    && item.fmt_value.double_value.is_finite()
                                    && item.fmt_value.double_value > 0.0
                                {
                                    sum += item.fmt_value.double_value;
                                }
                            }
                            let pct = sum.round().clamp(0.0, 100.0) as u32;
                            if let Ok(mut g) = cell.lock() {
                                *g = (Some(pct), Some("GPU 3D".to_string()));
                            }
                        }
                    }
                } else {
                    PdhCloseQuery(query);
                    query = std::ptr::null_mut();
                    counter = std::ptr::null_mut();
                    primed = false;
                }
            }

            std::thread::sleep(std::time::Duration::from_secs(4));
        }
    });
}

#[cfg(not(windows))]
pub fn spawn_gpu_sampler() {}

#[cfg(windows)]
pub fn get_system_metrics() -> SystemMetrics {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let (memory_load_pct, used_gb, total_gb) = unsafe {
        let mut status: MEMORYSTATUSEX = std::mem::zeroed();
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut status) != 0 {
            let total = status.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
            let avail = status.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0);
            let used = (total - avail).max(0.0);
            (
                status.dwMemoryLoad,
                (used * 10.0).round() / 10.0,
                (total * 10.0).round() / 10.0,
            )
        } else {
            (0, 0.0, 0.0)
        }
    };

    let cpu_load_pct = read_cpu_load_pct();
    let disks = list_all_disks();
    let primary_disk = disks
        .iter()
        .find(|d| d.drive.eq_ignore_ascii_case("C:"))
        .or_else(|| disks.first());
    let (disk_load_pct, disk_free_gb, disk_total_gb, disk_drive) = match primary_disk {
        Some(d) => (d.used_pct, d.free_gb, d.total_gb, d.drive.clone()),
        None => (0, 0.0, 0.0, "C:".to_string()),
    };
    let (gpu_load_pct, gpu_name) = CACHED_GPU_METRICS
        .get_or_init(|| Mutex::new((None, None)))
        .lock()
        .map(|g| g.clone())
        .unwrap_or((None, None));

    SystemMetrics {
        memory_load_pct,
        used_gb,
        total_gb,
        cpu_load_pct,
        gpu_load_pct,
        gpu_name,
        disk_load_pct,
        disk_free_gb,
        disk_total_gb,
        disk_drive,
        disks,
    }
}

#[cfg(not(windows))]
pub fn get_system_metrics() -> SystemMetrics {
    SystemMetrics {
        memory_load_pct: 0,
        used_gb: 0.0,
        total_gb: 0.0,
        cpu_load_pct: 0,
        gpu_load_pct: None,
        gpu_name: None,
        disk_load_pct: 0,
        disk_free_gb: 0.0,
        disk_total_gb: 0.0,
        disk_drive: "C:".to_string(),
        disks: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(hwnd: isize) -> WindowTarget {
        WindowTarget {
            hwnd,
            owner_pid: 42,
        }
    }

    #[test]
    fn explicit_selection_never_minimizes_the_active_session() {
        assert_eq!(window_action(false, true, false), WindowAction::Activate);
        assert_eq!(window_action(false, false, false), WindowAction::Activate);
        assert_eq!(window_action(false, true, true), WindowAction::Restore);
        assert_eq!(window_action(false, false, true), WindowAction::Restore);
    }

    #[test]
    fn single_icon_retains_click_to_minimize() {
        assert_eq!(window_action(true, true, false), WindowAction::Minimize);
        assert_eq!(window_action(true, false, false), WindowAction::Activate);
        assert_eq!(window_action(true, true, true), WindowAction::Restore);
    }

    #[test]
    fn cycles_through_all_sessions_despite_changing_z_order_and_shared_pid() {
        let mut group = [session(30), session(10), session(20)];
        let mut active = 999;
        for next in [30, 10, 20, 30, 10, 20] {
            let selected = select_session(&group, active).unwrap();
            assert_eq!(selected.hwnd, next);
            active = selected.hwnd;
            group.sort_by_key(|w| w.hwnd != active);
        }
    }

    #[test]
    fn a_row_names_one_window_even_when_another_session_is_active() {
        let selected = session(20);
        assert_eq!(select_session(&[selected], 30), Some(selected));
        assert_eq!(select_session(&[selected], 20), Some(selected));
        assert_eq!(select_session(&[], 20), None);
    }

    #[test]
    fn distinguishes_restoration_from_focus_errors() {
        assert!(activation_error(true, false).contains("minimizada"));
        assert!(activation_error(false, false).contains("rechazó"));
        assert!(activation_error(false, true).contains("foco"));
    }

    #[test]
    fn windows_shell_is_not_a_fullscreen_game() {
        assert!(is_start_surface("startmenuexperiencehost.exe"));
        assert!(is_start_surface("searchhost.exe"));
        assert!(!is_start_surface("windsurf.exe"));
        assert!(!is_start_surface("game.exe"));
    }

    #[test]
    fn recognizes_both_antigravity_binaries_and_windsurf() {
        for exe in ["Antigravity.exe", "Antigravity IDE.exe", "Windsurf.EXE"] {
            assert!(is_session_editor(exe));
        }
        assert!(!is_session_editor("Windsurf Helper.exe"));
        assert!(!is_session_editor("Code.exe"));
    }

    #[cfg(windows)]
    #[test]
    fn rejects_a_stale_session_instead_of_focusing_another_window() {
        let stale: WindowTarget = serde_json::from_str(r#"{"hwnd":0,"ownerPid":42}"#).unwrap();
        assert!(focus_window(vec![stale], false).is_err());
    }
}
