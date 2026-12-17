use base64::Engine;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct LnkResolution {
    pub target_path: Option<String>,
    pub args: Option<String>,
    pub icon_path: Option<String>,
    pub icon_index: i32,
}

pub struct IconCache {
    cache: Mutex<HashMap<String, String>>,
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn invalidate(&self, path: Option<&str>) {
        if let Ok(mut guard) = self.cache.lock() {
            match path {
                Some(p) if !p.trim().is_empty() => {
                    guard.remove(&p.trim().to_ascii_lowercase());
                }
                _ => {
                    guard.clear();
                }
            }
        }
    }

    pub fn get_icon_data_url(&self, path: &str) -> Option<String> {
        self.get_icon_data_url_with_hwnd(path, None)
    }

    pub fn get_icon_data_url_with_hwnd(&self, path: &str, hwnd: Option<isize>) -> Option<String> {
        let key = path.trim().to_ascii_lowercase();
        if key.is_empty() && hwnd.is_none() {
            return None;
        }
        if key.starts_with("http://") || key.starts_with("https://") {
            return None;
        }

        if !key.is_empty() {
            if let Ok(guard) = self.cache.lock() {
                if let Some(cached) = guard.get(&key) {
                    return Some(cached.clone());
                }
            }
        }

        // 1) Intentar extraer icono HD del archivo (.exe/.lnk/carpeta)
        let mut extracted = if !path.trim().is_empty() {
            extract_icon_png_data_url(path)
        } else {
            None
        };

        // 2) Si falló o devolvió vacío (común en juegos como Dota 2, apps protegidas o Store/UWP),
        //    extraer directamente el HICON vivo desde la ventana HWND (idéntico a la barra de Windows).
        if extracted.is_none() {
            if let Some(h) = hwnd {
                extracted = extract_window_icon_png_data_url(h);
            }
        }

        // JAMÁS cachear `None` permanentemente: si una app está arrancando, el siguiente intento volverá a extraer su icono.
        if let Some(ref url) = extracted {
            if !key.is_empty() {
                if let Ok(mut guard) = self.cache.lock() {
                    guard.insert(key, url.clone());
                }
            }
        }

        extracted
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn wide_buf_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end]).trim().to_string()
}

#[cfg(windows)]
fn expand_env_vars(raw: &str) -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn ExpandEnvironmentStringsW(lp_src: *const u16, lp_dst: *mut u16, n_size: u32) -> u32;
    }

    let trimmed = raw.trim();
    if !trimmed.contains('%') {
        return trimmed.to_string();
    }
    let src = to_wide_null(trimmed);
    let mut dst = [0u16; 1024];
    unsafe {
        let len = ExpandEnvironmentStringsW(src.as_ptr(), dst.as_mut_ptr(), dst.len() as u32);
        if len > 0 && (len as usize) <= dst.len() {
            wide_buf_to_string(&dst)
        } else {
            trimmed.to_string()
        }
    }
}

/// Resuelve un archivo `.lnk` de Windows a su `.exe` original, argumentos e icono personalizado
/// usando la API COM oficial `IShellLinkW` + `IPersistFile` (cero subprocesses).
#[cfg(windows)]
pub fn resolve_lnk(lnk_path: &Path) -> Option<LnkResolution> {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_SHELL_LINK: Guid = Guid {
        data1: 0x0002_1401,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_ISHELL_LINK_W: Guid = Guid {
        data1: 0x0002_14F9,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };
    const IID_IPERSIST_FILE: Guid = Guid {
        data1: 0x0000_010B,
        data2: 0x0000,
        data3: 0x0000,
        data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const STGM_READ: u32 = 0;
    const SLGP_RAWPATH: u32 = 4;

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_coinit: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            rclsid: *const Guid,
            p_unk_outer: *mut c_void,
            dw_cls_context: u32,
            riid: *const Guid,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    struct ComPtr(*mut c_void);
    impl ComPtr {
        unsafe fn vtbl(&self) -> *const *const c_void {
            *(self.0 as *const *const *const c_void)
        }
    }
    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let release: extern "system" fn(*mut c_void) -> u32 =
                        std::mem::transmute(*self.vtbl().add(2));
                    release(self.0);
                }
                self.0 = std::ptr::null_mut();
            }
        }
    }

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    if !lnk_path.is_file() {
        return None;
    }

    unsafe {
        let hr_init = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let _com = ComGuard(hr_init == 0 || hr_init == 1);

        let mut sl_raw: *mut c_void = std::ptr::null_mut();
        if CoCreateInstance(
            &CLSID_SHELL_LINK,
            std::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut sl_raw,
        ) != 0
            || sl_raw.is_null()
        {
            return None;
        }
        let sl = ComPtr(sl_raw);

        // QueryInterface -> IPersistFile
        let qi: extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
            std::mem::transmute(*sl.vtbl().add(0));
        let mut pf_raw: *mut c_void = std::ptr::null_mut();
        if qi(sl.0, &IID_IPERSIST_FILE, &mut pf_raw) != 0 || pf_raw.is_null() {
            return None;
        }
        let pf = ComPtr(pf_raw);

        // IPersistFile::Load (slot 5)
        let load_fn: extern "system" fn(*mut c_void, *const u16, u32) -> i32 =
            std::mem::transmute(*pf.vtbl().add(5));
        let lnk_w = to_wide_null(&lnk_path.to_string_lossy());
        if load_fn(pf.0, lnk_w.as_ptr(), STGM_READ) != 0 {
            return None;
        }

        // IShellLinkW::GetPath (slot 3)
        let get_path_fn: extern "system" fn(*mut c_void, *mut u16, i32, *mut c_void, u32) -> i32 =
            std::mem::transmute(*sl.vtbl().add(3));
        let mut path_buf = [0u16; 1024];
        let mut target_path = None;
        if get_path_fn(
            sl.0,
            path_buf.as_mut_ptr(),
            path_buf.len() as i32,
            std::ptr::null_mut(),
            0,
        ) == 0
        {
            let s = expand_env_vars(&wide_buf_to_string(&path_buf));
            if !s.is_empty() {
                target_path = Some(s);
            }
        }
        if target_path.is_none() {
            let mut raw_buf = [0u16; 1024];
            if get_path_fn(
                sl.0,
                raw_buf.as_mut_ptr(),
                raw_buf.len() as i32,
                std::ptr::null_mut(),
                SLGP_RAWPATH,
            ) == 0
            {
                let s = expand_env_vars(&wide_buf_to_string(&raw_buf));
                if !s.is_empty() {
                    target_path = Some(s);
                }
            }
        }

        // IShellLinkW::GetArguments (slot 10)
        let get_args_fn: extern "system" fn(*mut c_void, *mut u16, i32) -> i32 =
            std::mem::transmute(*sl.vtbl().add(10));
        let mut args_buf = [0u16; 1024];
        let args = if get_args_fn(sl.0, args_buf.as_mut_ptr(), args_buf.len() as i32) == 0 {
            let s = wide_buf_to_string(&args_buf);
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            None
        };

        // IShellLinkW::GetIconLocation (slot 16)
        let get_icon_fn: extern "system" fn(*mut c_void, *mut u16, i32, *mut i32) -> i32 =
            std::mem::transmute(*sl.vtbl().add(16));
        let mut icon_buf = [0u16; 1024];
        let mut icon_index: i32 = 0;
        let icon_path = if get_icon_fn(
            sl.0,
            icon_buf.as_mut_ptr(),
            icon_buf.len() as i32,
            &mut icon_index,
        ) == 0
        {
            let s = expand_env_vars(&wide_buf_to_string(&icon_buf));
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            None
        };

        Some(LnkResolution {
            target_path,
            args,
            icon_path,
            icon_index,
        })
    }
}

#[cfg(not(windows))]
pub fn resolve_lnk(_lnk_path: &Path) -> Option<LnkResolution> {
    None
}

#[cfg(windows)]
fn extract_hicon_private(
    file_path: &str,
    icon_index: i32,
    size: i32,
) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

    #[link(name = "user32")]
    extern "system" {
        fn PrivateExtractIconsW(
            sz_file_name: *const u16,
            n_icon_index: i32,
            cx_icon: i32,
            cy_icon: i32,
            phicon: *mut HICON,
            piconid: *mut u32,
            n_icons: u32,
            flags: u32,
        ) -> u32;
    }

    let wide = to_wide_null(file_path);
    let mut hicon: HICON = std::ptr::null_mut();
    let mut icon_id: u32 = 0;
    unsafe {
        let count = PrivateExtractIconsW(
            wide.as_ptr(),
            icon_index,
            size,
            size,
            &mut hicon,
            &mut icon_id,
            1,
            0,
        );
        if count > 0 && !hicon.is_null() {
            hicon
        } else {
            std::ptr::null_mut()
        }
    }
}

/// Extrae el icono base de la Shell ImageList (48×48 `SHIL_EXTRALARGE`) usando `ILD_TRANSPARENT`
/// SIN `ILD_OVERLAYMASK`, lo que garantiza un icono nítido y 100% LIBRE de la flecha de acceso directo.
#[cfg(windows)]
fn extract_hicon_from_shell_imagelist(
    path: &str,
) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use std::ffi::c_void;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    };
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_SYSICONINDEX, SHGFI_USEFILEATTRIBUTES,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const IID_IIMAGE_LIST: Guid = Guid {
        data1: 0x46EB_5926,
        data2: 0x582E,
        data3: 0x4017,
        data4: [0x9F, 0xDF, 0xE8, 0x99, 0x8D, 0xAA, 0x09, 0x50],
    };
    const SHIL_EXTRALARGE: i32 = 2; // 48x48
    const ILD_TRANSPARENT: u32 = 0x0000_0001;

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
        fn CoUninitialize();
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHGetImageList(i_image_list: i32, riid: *const Guid, ppv_obj: *mut *mut c_void) -> i32;
    }

    let wide = to_wide_null(path);
    let p = Path::new(path);
    let exists = p.exists();
    let attrs = if p.is_dir() {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let mut flags = SHGFI_SYSICONINDEX;
    if !exists {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }

    unsafe {
        // Garantizar COM inicializado en hilos de trabajo de Tauri para que SHGetImageList nunca falle silenciosamente
        let com_hr = CoInitializeEx(std::ptr::null_mut(), 0x2); // COINIT_APARTMENTTHREADED
        let com_inited = com_hr == 0 || com_hr == 1;
        struct ComGuard(bool);
        impl Drop for ComGuard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe {
                        CoUninitialize();
                    }
                }
            }
        }
        let _com_guard = ComGuard(com_inited);

        let mut shfi: SHFILEINFOW = std::mem::zeroed();
        let res = SHGetFileInfoW(
            wide.as_ptr(),
            attrs,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        );
        if res == 0 {
            return std::ptr::null_mut();
        }

        let mut list_raw: *mut c_void = std::ptr::null_mut();
        if SHGetImageList(SHIL_EXTRALARGE, &IID_IIMAGE_LIST, &mut list_raw) != 0
            || list_raw.is_null()
        {
            return std::ptr::null_mut();
        }

        let vtbl = *(list_raw as *const *const *const c_void);
        // IImageList::GetIcon (slot 10)
        let get_icon: extern "system" fn(*mut c_void, i32, u32, *mut HICON) -> i32 =
            std::mem::transmute(*vtbl.add(10));
        let mut hicon: HICON = std::ptr::null_mut();
        let hr = get_icon(list_raw, shfi.iIcon, ILD_TRANSPARENT, &mut hicon);

        let release: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vtbl.add(2));
        release(list_raw);

        if hr == 0 && !hicon.is_null() {
            hicon
        } else {
            std::ptr::null_mut()
        }
    }
}

#[cfg(windows)]
fn extract_hicon_legacy(path: &str) -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
    };
    use windows_sys::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
    };

    let wide = to_wide_null(path);
    let p = Path::new(path);
    let exists = p.exists();
    let attrs = if p.is_dir() {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let mut flags = SHGFI_ICON | SHGFI_LARGEICON;
    if !exists {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }

    unsafe {
        let mut shfi: SHFILEINFOW = std::mem::zeroed();
        let res = SHGetFileInfoW(
            wide.as_ptr(),
            attrs,
            &mut shfi,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        );
        if res != 0 {
            shfi.hIcon
        } else {
            std::ptr::null_mut()
        }
    }
}

/// Extrae el icono vivo de una ventana abierta (WM_GETICON / GCLP_HICON) sin destruir el handle ajeno.
/// Garantiza iconos reales para juegos (Dota 2, Steam, Source 2), apps Electron y UWP protegidas.
#[cfg(windows)]
fn extract_window_icon_png_data_url(hwnd_raw: isize) -> Option<String> {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassLongPtrW, SendMessageTimeoutW, GCLP_HICON, GCLP_HICONSM, HICON, ICON_BIG,
        ICON_SMALL2, SMTO_ABORTIFHUNG, WM_GETICON,
    };

    let hwnd = hwnd_raw as HWND;
    if hwnd.is_null() {
        return None;
    }

    unsafe {
        let try_msg = |wparam: usize| -> HICON {
            let mut out: usize = 0;
            let ok =
                SendMessageTimeoutW(hwnd, WM_GETICON, wparam, 0, SMTO_ABORTIFHUNG, 140, &mut out);
            if ok != 0 && out != 0 {
                out as HICON
            } else {
                std::ptr::null_mut()
            }
        };

        let candidates = [
            try_msg(ICON_BIG as usize),
            GetClassLongPtrW(hwnd, GCLP_HICON) as HICON,
            try_msg(ICON_SMALL2 as usize),
            GetClassLongPtrW(hwnd, GCLP_HICONSM) as HICON,
        ];

        for hicon in candidates {
            if !hicon.is_null() {
                if let Some(url) = hicon_to_png_data_url_owned(hicon, false) {
                    return Some(url);
                }
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn extract_window_icon_png_data_url(_hwnd_raw: isize) -> Option<String> {
    None
}

#[cfg(windows)]
fn hicon_to_png_data_url(
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<String> {
    hicon_to_png_data_url_owned(hicon, true)
}

#[cfg(windows)]
fn hicon_to_png_data_url_owned(
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
    destroy_after: bool,
) -> Option<String> {
    use windows_sys::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    if hicon.is_null() {
        return None;
    }

    unsafe {
        let mut icon_info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(hicon, &mut icon_info) == 0 {
            if destroy_after {
                DestroyIcon(hicon);
            }
            return None;
        }

        let mut result = None;

        if !icon_info.hbmColor.is_null() {
            let mut bmp: BITMAP = std::mem::zeroed();
            let got = GetObjectW(
                icon_info.hbmColor,
                std::mem::size_of::<BITMAP>() as i32,
                &mut bmp as *mut BITMAP as *mut _,
            );

            if got != 0 && bmp.bmWidth > 0 && bmp.bmHeight > 0 {
                let width = bmp.bmWidth as u32;
                let height = bmp.bmHeight as u32;
                let mut bi: BITMAPINFO = std::mem::zeroed();
                bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = bmp.bmWidth;
                bi.bmiHeader.biHeight = -bmp.bmHeight;
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                bi.bmiHeader.biCompression = BI_RGB;

                let mut bgra = vec![0u8; (width * height * 4) as usize];
                let hdc = GetDC(std::ptr::null_mut());
                if !hdc.is_null() {
                    let scanlines = GetDIBits(
                        hdc,
                        icon_info.hbmColor,
                        0,
                        height,
                        bgra.as_mut_ptr() as *mut _,
                        &mut bi,
                        DIB_RGB_COLORS,
                    );

                    if scanlines > 0 {
                        let has_alpha = bgra.as_chunks::<4>().0.iter().any(|px| px[3] > 0);
                        let mut mask_pixels = Vec::new();
                        if !has_alpha && !icon_info.hbmMask.is_null() {
                            mask_pixels.resize((width * height * 4) as usize, 0u8);
                            GetDIBits(
                                hdc,
                                icon_info.hbmMask,
                                0,
                                height,
                                mask_pixels.as_mut_ptr() as *mut _,
                                &mut bi,
                                DIB_RGB_COLORS,
                            );
                        }

                        let mut rgba = vec![0u8; (width * height * 4) as usize];
                        let mut visible_pixels = 0usize;
                        for (i, px) in bgra.as_chunks::<4>().0.iter().enumerate() {
                            let off = i * 4;
                            rgba[off] = px[2];
                            rgba[off + 1] = px[1];
                            rgba[off + 2] = px[0];
                            let alpha = if has_alpha {
                                px[3]
                            } else if !mask_pixels.is_empty() {
                                if mask_pixels[off] == 0 {
                                    255
                                } else {
                                    0
                                }
                            } else {
                                255
                            };
                            rgba[off + 3] = alpha;
                            if alpha > 8 {
                                visible_pixels += 1;
                            }
                        }

                        // Evitar devolver iconos completamente transparentes/vacíos (permite caer al fallback)
                        if visible_pixels >= 8 {
                            if let Some(png_bytes) = encode_rgba_png(width, height, &rgba) {
                                let b64 =
                                    base64::engine::general_purpose::STANDARD.encode(png_bytes);
                                result = Some(format!("data:image/png;base64,{b64}"));
                            }
                        }
                    }

                    ReleaseDC(std::ptr::null_mut(), hdc);
                }
            }
        }

        if !icon_info.hbmColor.is_null() {
            DeleteObject(icon_info.hbmColor);
        }
        if !icon_info.hbmMask.is_null() {
            DeleteObject(icon_info.hbmMask);
        }
        if destroy_after {
            DestroyIcon(hicon);
        }

        result
    }
}

#[cfg(windows)]
fn extract_icon_png_data_url(path: &str) -> Option<String> {
    let p = Path::new(path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    // 1) Si es acceso directo (.lnk): resolver al icono personalizado o .exe original (0 flecha de acceso directo)
    if ext == "lnk" {
        if let Some(lnk) = resolve_lnk(p) {
            if let Some(ref ic_path) = lnk.icon_path {
                if Path::new(ic_path).is_file() {
                    let h = extract_hicon_private(ic_path, lnk.icon_index, 64);
                    if let Some(url) = hicon_to_png_data_url(h) {
                        return Some(url);
                    }
                }
            }
            if let Some(ref target) = lnk.target_path {
                if Path::new(target).exists() {
                    let h = extract_hicon_private(target, 0, 64);
                    if let Some(url) = hicon_to_png_data_url(h) {
                        return Some(url);
                    }
                    let h2 = extract_hicon_from_shell_imagelist(target);
                    if let Some(url) = hicon_to_png_data_url(h2) {
                        return Some(url);
                    }
                }
            }
        }
        // Respaldo para accesos directos UWP/Store: usar IImageList SIN ILD_OVERLAYMASK (sin flechita!)
        let h_clean = extract_hicon_from_shell_imagelist(path);
        if let Some(url) = hicon_to_png_data_url(h_clean) {
            return Some(url);
        }
    }

    // 2) Ejecutables (.exe / .ico / .dll): extraer a 64×64 limpio sin overlay
    if matches!(ext.as_str(), "exe" | "ico" | "dll") && p.is_file() {
        let h = extract_hicon_private(path, 0, 64);
        if let Some(url) = hicon_to_png_data_url(h) {
            return Some(url);
        }
    }

    // 3) Carpetas y demás archivos: icono base 48×48 de Shell ImageList sin flecha de acceso directo
    let h_img = extract_hicon_from_shell_imagelist(path);
    if let Some(url) = hicon_to_png_data_url(h_img) {
        return Some(url);
    }

    hicon_to_png_data_url(extract_hicon_legacy(path))
}

#[cfg(not(windows))]
fn extract_icon_png_data_url(_path: &str) -> Option<String> {
    None
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(out)
}
