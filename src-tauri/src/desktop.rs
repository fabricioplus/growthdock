//! Controla únicamente la visibilidad en la vista del escritorio del Explorador.
#[cfg(windows)]
pub fn icons_hidden(request: Option<bool>) -> Result<bool, String> {
    match shell_flags(request) {
        Ok(actual) => Ok(actual),
        Err(_) => explorer_view(request).ok_or_else(||
            "Escritorio no disponible. Haz clic derecho en el escritorio → Ver → Mostrar iconos del escritorio.".to_string()
        ),
    }
}

// Algunas sesiones no exponen la vista mediante COM. Consultar únicamente la
// lista del escritorio de Explorer, nunca la de una carpeta abierta.
#[cfg(windows)]
fn explorer_view(request: Option<bool>) -> Option<bool> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetShellWindow, GetWindowLongW, GetWindowThreadProcessId, IsWindow,
        SendMessageTimeoutW, GWL_STYLE, SMTO_ABORTIFHUNG, SMTO_ERRORONEXIT, WM_COMMAND, WS_VISIBLE,
    };
    let class = |name: &str| name.encode_utf16().chain([0]).collect::<Vec<_>>();
    let desktop = class("SHELLDLL_DefView");
    let folder = class("SysListView32");
    let worker = class("WorkerW");
    let mut owner = 0;
    unsafe {
        let shell = GetShellWindow();
        if shell.is_null() || GetWindowThreadProcessId(shell, &mut owner) == 0 || owner == 0 {
            return None;
        }
        let mut view = FindWindowExW(shell, null_mut(), desktop.as_ptr(), null());
        let mut host = null_mut();
        while view.is_null() {
            host = FindWindowExW(null_mut(), host, worker.as_ptr(), null());
            if host.is_null() {
                return None;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(host, &mut pid);
            if pid == owner {
                view = FindWindowExW(host, null_mut(), desktop.as_ptr(), null());
            }
        }
        let icons = FindWindowExW(view, null_mut(), folder.as_ptr(), null());
        if icons.is_null() {
            return None;
        }
        let mut view_owner = 0;
        GetWindowThreadProcessId(view, &mut view_owner);
        if view_owner != owner {
            return None;
        }
        let state = || {
            let style = GetWindowLongW(icons, GWL_STYLE) as u32;
            (IsWindow(icons) != 0 && style != 0).then_some(style & WS_VISIBLE == 0)
        };
        let current = state()?;
        if request.is_none_or(|want| want == current) {
            return Some(current);
        }
        // Comando del menú Ver. Enviar una sola vez y confirmar el resultado.
        let mut ignored = 0;
        if SendMessageTimeoutW(
            view,
            WM_COMMAND,
            0x7402,
            0,
            SMTO_ABORTIFHUNG | SMTO_ERRORONEXIT,
            700,
            &mut ignored,
        ) == 0
        {
            return None;
        }
        let after = state()?;
        (Some(after) == request).then_some(after)
    }
}

#[cfg(windows)]
fn shell_flags(request: Option<bool>) -> Result<bool, String> {
    use windows::{
        core::Interface,
        Win32::{
            System::{
                Com::{
                    CoCreateInstance, CoInitializeEx, CoUninitialize, IServiceProvider,
                    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED,
                },
                Variant::VARIANT,
            },
            UI::Shell::{
                IFolderView2, IShellBrowser, IShellWindows, SID_STopLevelBrowser, ShellWindows,
                FWF_NOICONS, SWC_DESKTOP, SWFO_NEEDDISPATCH,
            },
        },
    };
    // Un hilo STA propio evita cambiar el modelo COM de Tauri.
    std::thread::spawn(move || unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let result = (|| -> windows::core::Result<bool> {
            let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let mut hwnd = 0;
            let empty = VARIANT::default();
            let desktop =
                shell.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
            let services: IServiceProvider = desktop.cast()?;
            let browser: IShellBrowser = services.QueryService(&SID_STopLevelBrowser)?;
            let view: IFolderView2 = browser.QueryActiveShellView()?.cast()?;
            let mask = FWF_NOICONS.0 as u32;
            if let Some(hidden) = request {
                view.SetCurrentFolderFlags(mask, if hidden { mask } else { 0 })?;
            }
            Ok(view.GetCurrentFolderFlags()? & mask != 0)
        })();
        CoUninitialize();
        let actual =
            result.map_err(|e| format!("No se pudo consultar el escritorio de Windows ({e})."))?;
        if request.is_some_and(|hidden| hidden != actual) {
            return Err("Windows no aplicó el cambio. Usa el menú Ver del escritorio.".into());
        }
        Ok(actual)
    })
    .join()
    .map_err(|_| "No se pudo acceder al Explorador.".to_string())?
}

#[cfg(not(windows))]
pub fn icons_hidden(_request: Option<bool>) -> Result<bool, String> {
    Err("Se requiere el escritorio de Windows.".into())
}
