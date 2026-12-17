use crate::windows_tracker;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTrayApp {
    pub id: String,
    pub name: String,
    pub tooltip: String,
    pub exe_name: String,
    pub exe_path: String,
    pub pid: u32,
    pub promoted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemTraySnapshot {
    pub apps: Vec<SystemTrayApp>,
    pub network_online: bool,
}

const IGNORED_TRAY_EXES: &[&str] = &[
    "explorer",
    "growthdock",
    "sihost",
    "shellexperiencehost",
    "startmenuexperiencehost",
    "textinputhost",
    "searchhost",
    "ctfmon",
    "applicationframehost",
    "systemsettings",
    "securityhealthsystray",
    "runtimebroker",
    "svchost",
];

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn query_process_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid <= 4 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok != 0 && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn running_processes_by_stem() -> HashMap<String, (u32, String, String)> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::CloseHandle;

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut c_void;
        fn Process32FirstW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(h_snapshot: *mut c_void, lppe: *mut ProcessEntry32W) -> i32;
    }

    let mut map: HashMap<String, (u32, String, String)> = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return map;
        }
        let mut entry: ProcessEntry32W = std::mem::zeroed();
        entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let nul = entry
                    .sz_exe_file
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.sz_exe_file.len());
                let exe_name = String::from_utf16_lossy(&entry.sz_exe_file[..nul]);
                let stem = Path::new(&exe_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&exe_name)
                    .to_ascii_lowercase();

                if !stem.is_empty() && !map.contains_key(&stem) && entry.th32_process_id > 4 {
                    if let Some(full_path) = query_process_path(entry.th32_process_id) {
                        map.insert(stem, (entry.th32_process_id, exe_name, full_path));
                    }
                }

                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap as _);
    }
    map
}

fn friendly_tray_name(stem: &str, tooltip: &str) -> String {
    let tip = tooltip.trim();
    if !tip.is_empty() && tip.len() <= 38 {
        if let Some(head) = tip.split(" - ").next() {
            let clean = head.trim();
            if !clean.is_empty() {
                return clean.to_string();
            }
        }
    }
    match stem {
        "whatsapp.root" | "whatsapp" => "WhatsApp".to_string(),
        "idman" => "Internet Download Manager".to_string(),
        "steam" => "Steam".to_string(),
        "discord" => "Discord".to_string(),
        "spotify" => "Spotify".to_string(),
        "deepl" => "DeepL".to_string(),
        "deepcool" => "DeepCool".to_string(),
        "chatgpt" | "chatgpt classic" => "ChatGPT".to_string(),
        "claude" => "Claude".to_string(),
        "onedrive" => "OneDrive".to_string(),
        "dsatray" => "Intel Driver Assistant".to_string(),
        "intelgraphicssoftware" => "Intel Graphics".to_string(),
        "nvcontainer" | "nvidia overlay" | "nvtray" => "NVIDIA".to_string(),
        "obs64" => "OBS Studio".to_string(),
        "telegram" => "Telegram".to_string(),
        "powertoys" | "powertoys.settings" => "PowerToys".to_string(),
        "brave" => "Brave".to_string(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "App".to_string(),
            }
        }
    }
}

/// Detecta si hay conexión de red activa (Wi-Fi / Ethernet) vía `iphlpapi::GetIfTable` (0 consolas).
#[cfg(windows)]
fn is_network_connected() -> bool {
    const MIB_IF_TYPE_ETHERNET_CSMACD: u32 = 6;
    const IF_TYPE_IEEE80211: u32 = 71;
    const IF_OPER_STATUS_OPERATIONAL: u32 = 5;

    #[repr(C)]
    struct MibIfRow {
        wsz_name: [u16; 256],
        dw_index: u32,
        dw_type: u32,
        dw_mtu: u32,
        dw_speed: u32,
        dw_phys_addr_len: u32,
        b_phys_addr: [u8; 8],
        dw_admin_status: u32,
        dw_oper_status: u32,
        dw_last_change: u32,
        dw_in_octets: u32,
        dw_in_ucast_pkts: u32,
        dw_in_nucast_pkts: u32,
        dw_in_discards: u32,
        dw_in_errors: u32,
        dw_in_unknown_protos: u32,
        dw_out_octets: u32,
        dw_out_ucast_pkts: u32,
        dw_out_nucast_pkts: u32,
        dw_out_discards: u32,
        dw_out_errors: u32,
        dw_out_qlen: u32,
        dw_descr_len: u32,
        b_descr: [u8; 256],
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetIfTable(p_if_table: *mut u8, pdw_size: *mut u32, b_order: i32) -> u32;
    }

    unsafe {
        let mut size: u32 = 0;
        let _ = GetIfTable(std::ptr::null_mut(), &mut size, 0);
        if size < 4 {
            return true;
        }
        let mut buf = vec![0u8; size as usize + 128];
        let mut sz = buf.len() as u32;
        if GetIfTable(buf.as_mut_ptr(), &mut sz, 0) != 0 {
            return true;
        }
        let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
        let row_size = std::mem::size_of::<MibIfRow>();
        for i in 0..count {
            let offset = 4 + i * row_size;
            if offset + row_size > buf.len() {
                break;
            }
            let row = std::ptr::read_unaligned(buf.as_ptr().add(offset) as *const MibIfRow);
            if (row.dw_type == MIB_IF_TYPE_ETHERNET_CSMACD || row.dw_type == IF_TYPE_IEEE80211)
                && row.dw_oper_status == IF_OPER_STATUS_OPERATIONAL
                && (row.dw_in_octets > 0 || row.dw_out_octets > 0)
            {
                return true;
            }
        }
    }
    false
}

/// Lee los iconos reales de la bandeja del sistema de Windows 11 desde
/// `HKCU\Control Panel\NotifyIconSettings` cruzados con procesos vivos (0 subprocesses).
#[cfg(windows)]
pub fn list_system_tray_snapshot() -> SystemTraySnapshot {
    use std::ffi::c_void;

    type HKey = *mut c_void;
    const HKEY_CURRENT_USER: HKey = 0x8000_0001usize as HKey;
    const KEY_READ: u32 = 0x20019;
    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;
    const REG_DWORD: u32 = 4;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(
            h_key: HKey,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut HKey,
        ) -> i32;
        fn RegEnumKeyExW(
            h_key: HKey,
            dw_index: u32,
            lp_name: *mut u16,
            lpcch_name: *mut u32,
            lp_reserved: *mut u32,
            lp_class: *mut u16,
            lpcch_class: *mut u32,
            lpft_last_write_time: *mut c_void,
        ) -> i32;
        fn RegQueryValueExW(
            h_key: HKey,
            lp_value_name: *const u16,
            lp_reserved: *mut u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegCloseKey(h_key: HKey) -> i32;
    }

    unsafe fn read_reg_string(key: HKey, val_name: &str) -> Option<String> {
        let name_w = to_wide_null(val_name);
        let mut rtype: u32 = 0;
        let mut size: u32 = 0;
        if RegQueryValueExW(
            key,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            &mut rtype,
            std::ptr::null_mut(),
            &mut size,
        ) != 0
            || size < 2
            || (rtype != REG_SZ && rtype != REG_EXPAND_SZ)
        {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        if RegQueryValueExW(
            key,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            &mut rtype,
            buf.as_mut_ptr(),
            &mut size,
        ) != 0
        {
            return None;
        }
        let u16s: Vec<u16> = buf
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&w| w != 0)
            .collect();
        let s = String::from_utf16_lossy(&u16s).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }

    unsafe fn read_reg_dword(key: HKey, val_name: &str) -> Option<u32> {
        let name_w = to_wide_null(val_name);
        let mut rtype: u32 = 0;
        let mut data: u32 = 0;
        let mut size: u32 = 4;
        if RegQueryValueExW(
            key,
            name_w.as_ptr(),
            std::ptr::null_mut(),
            &mut rtype,
            &mut data as *mut u32 as *mut u8,
            &mut size,
        ) == 0
            && rtype == REG_DWORD
        {
            Some(data)
        } else {
            None
        }
    }

    let running = running_processes_by_stem();
    let mut apps_by_stem: HashMap<String, SystemTrayApp> = HashMap::new();
    let mut seen_paths: HashSet<String> = HashSet::new();

    unsafe {
        let root_path = to_wide_null(r"Control Panel\NotifyIconSettings");
        let mut root_key: HKey = std::ptr::null_mut();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            root_path.as_ptr(),
            0,
            KEY_READ,
            &mut root_key,
        ) == 0
            && !root_key.is_null()
        {
            let mut idx: u32 = 0;
            loop {
                let mut sub_buf = [0u16; 256];
                let mut sub_len = sub_buf.len() as u32;
                let res = RegEnumKeyExW(
                    root_key,
                    idx,
                    sub_buf.as_mut_ptr(),
                    &mut sub_len,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                );
                if res != 0 {
                    break;
                }
                idx += 1;

                let mut sub_key: HKey = std::ptr::null_mut();
                if RegOpenKeyExW(root_key, sub_buf.as_ptr(), 0, KEY_READ, &mut sub_key) != 0
                    || sub_key.is_null()
                {
                    continue;
                }

                let reg_exe = read_reg_string(sub_key, "ExecutablePath");
                let tooltip = read_reg_string(sub_key, "InitialTooltip").unwrap_or_default();
                let promoted = read_reg_dword(sub_key, "IsPromoted").unwrap_or(0) == 1;
                RegCloseKey(sub_key);

                let Some(reg_exe) = reg_exe else {
                    continue;
                };
                let stem = Path::new(&reg_exe)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();

                if stem.is_empty() || IGNORED_TRAY_EXES.iter().any(|&ex| ex == stem) {
                    continue;
                }

                let Some((pid, exe_name, live_path)) = running.get(&stem) else {
                    continue;
                };

                // Si ya existe para este ejecutable, conservar la entrada con mejor tooltip o promoted=true
                if let Some(existing) = apps_by_stem.get_mut(&stem) {
                    if promoted && !existing.promoted {
                        existing.promoted = true;
                    }
                    if existing.tooltip.is_empty() && !tooltip.is_empty() {
                        existing.tooltip = tooltip.clone();
                        existing.name = friendly_tray_name(&stem, &tooltip);
                    }
                    continue;
                }

                let lower_path = live_path.to_ascii_lowercase();
                if !seen_paths.insert(lower_path) {
                    continue;
                }

                let name = friendly_tray_name(&stem, &tooltip);
                apps_by_stem.insert(
                    stem.clone(),
                    SystemTrayApp {
                        id: format!("tray-{stem}"),
                        name: name.clone(),
                        tooltip: if tooltip.is_empty() { name } else { tooltip },
                        exe_name: exe_name.clone(),
                        exe_path: live_path.clone(),
                        pid: *pid,
                        promoted,
                    },
                );
            }
            RegCloseKey(root_key);
        }
    }

    let mut apps: Vec<SystemTrayApp> = apps_by_stem.into_values().collect();
    apps.sort_by(|a, b| {
        b.promoted
            .cmp(&a.promoted)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    // Limitar a 16 iconos para mantener la micro-fila inferior ultra limpia y estética
    apps.truncate(16);

    SystemTraySnapshot {
        apps,
        network_online: is_network_connected(),
    }
}

#[cfg(not(windows))]
pub fn list_system_tray_snapshot() -> SystemTraySnapshot {
    SystemTraySnapshot {
        apps: Vec::new(),
        network_online: true,
    }
}

#[cfg(windows)]
mod uia_tray {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, ShowWindow, SW_HIDE};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_CUIAUTOMATION8: Guid = Guid {
        data1: 0xe22ad333,
        data2: 0xb25f,
        data3: 0x460c,
        data4: [0x83, 0xd0, 0x05, 0x81, 0x10, 0x73, 0x95, 0xc9],
    };
    const CLSID_CUIAUTOMATION: Guid = Guid {
        data1: 0xff48dba4,
        data2: 0x60ef,
        data3: 0x4201,
        data4: [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
    };
    const IID_IUIAUTOMATION: Guid = Guid {
        data1: 0x30cbe57d,
        data2: 0xd9d0,
        data3: 0x452a,
        data4: [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
    };
    const IID_IUIAUTOMATION_ELEMENT3: Guid = Guid {
        data1: 0x8471df34,
        data2: 0xaee0,
        data3: 0x4a01,
        data4: [0xa7, 0xde, 0x7d, 0xb9, 0xaf, 0x12, 0xc2, 0x96],
    };
    const IID_IUIAUTOMATION_INVOKE_PATTERN: Guid = Guid {
        data1: 0xfb377fbe,
        data2: 0x8ea6,
        data3: 0x46d5,
        data4: [0x9c, 0x73, 0x64, 0x99, 0x64, 0x2d, 0x30, 0x59],
    };

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const CLSCTX_INPROC_SERVER: u32 = 0x1;
    const TREE_SCOPE_DESCENDANTS: i32 = 4;
    const UIA_INVOKE_PATTERN_ID: i32 = 10000;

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

    #[link(name = "oleaut32")]
    extern "system" {
        fn SysFreeString(bstr: *mut u16);
        fn SysStringLen(bstr: *mut u16) -> u32;
    }

    struct ComPtr(*mut c_void);
    impl ComPtr {
        unsafe fn vtbl(&self) -> *const *const c_void {
            *(self.0 as *const *const *const c_void)
        }
        unsafe fn query_interface(&self, iid: &Guid) -> Option<ComPtr> {
            if self.0.is_null() {
                return None;
            }
            let f: extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32 =
                std::mem::transmute(*self.vtbl().add(0));
            let mut out: *mut c_void = std::ptr::null_mut();
            if f(self.0, iid, &mut out) == 0 && !out.is_null() {
                Some(ComPtr(out))
            } else {
                None
            }
        }
    }
    impl Drop for ComPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let f: extern "system" fn(*mut c_void) -> u32 =
                        std::mem::transmute(*self.vtbl().add(2));
                    f(self.0);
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

    unsafe fn bstr_to_string(bstr: *mut u16) -> String {
        if bstr.is_null() {
            return String::new();
        }
        let len = SysStringLen(bstr) as usize;
        let slice = std::slice::from_raw_parts(bstr, len);
        let s = String::from_utf16_lossy(slice);
        SysFreeString(bstr);
        s
    }

    unsafe fn get_bstr_prop(el: &ComPtr, slot: usize) -> String {
        let f: extern "system" fn(*mut c_void, *mut *mut u16) -> i32 =
            std::mem::transmute(*el.vtbl().add(slot));
        let mut bstr: *mut u16 = std::ptr::null_mut();
        if f(el.0, &mut bstr) == 0 {
            bstr_to_string(bstr)
        } else {
            String::new()
        }
    }

    unsafe fn invoke_element(el: &ComPtr) -> bool {
        let get_pat: extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*el.vtbl().add(16));
        let mut pat_unk: *mut c_void = std::ptr::null_mut();
        if get_pat(el.0, UIA_INVOKE_PATTERN_ID, &mut pat_unk) != 0 || pat_unk.is_null() {
            return false;
        }
        let pat_ptr = ComPtr(pat_unk);
        let Some(inv) = pat_ptr.query_interface(&IID_IUIAUTOMATION_INVOKE_PATTERN) else {
            return false;
        };
        let invoke_fn: extern "system" fn(*mut c_void) -> i32 =
            std::mem::transmute(*inv.vtbl().add(3));
        invoke_fn(inv.0) == 0
    }

    unsafe fn show_context_menu_element(el: &ComPtr) -> bool {
        let Some(el3) = el.query_interface(&IID_IUIAUTOMATION_ELEMENT3) else {
            return false;
        };
        let show_fn: extern "system" fn(*mut c_void) -> i32 =
            std::mem::transmute(*el3.vtbl().add(91));
        show_fn(el3.0) == 0
    }

    unsafe fn create_uia() -> Option<(ComGuard, ComPtr, ComPtr)> {
        let hr = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
        // S_OK (0) o S_FALSE (1) requieren CoUninitialize; RPC_E_CHANGED_MODE (0x80010106) ya está inicializado
        let should_uninit = hr == 0 || hr == 1;
        let guard = ComGuard(should_uninit);

        let mut uia_raw: *mut c_void = std::ptr::null_mut();
        let hr_create = CoCreateInstance(
            &CLSID_CUIAUTOMATION8,
            std::ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_IUIAUTOMATION,
            &mut uia_raw,
        );
        if hr_create != 0 || uia_raw.is_null() {
            let _ = CoCreateInstance(
                &CLSID_CUIAUTOMATION,
                std::ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_IUIAUTOMATION,
                &mut uia_raw,
            );
        }
        if uia_raw.is_null() {
            return None;
        }
        let uia = ComPtr(uia_raw);

        let create_true: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*uia.vtbl().add(21));
        let mut cond_raw: *mut c_void = std::ptr::null_mut();
        if create_true(uia.0, &mut cond_raw) != 0 || cond_raw.is_null() {
            return None;
        }
        Some((guard, uia, ComPtr(cond_raw)))
    }

    unsafe fn find_descendants(
        uia: &ComPtr,
        cond: &ComPtr,
        hwnd: HWND,
    ) -> Vec<(String, String, String, ComPtr)> {
        let mut out = Vec::new();
        if hwnd.is_null() {
            return out;
        }
        let from_hwnd: extern "system" fn(*mut c_void, HWND, *mut *mut c_void) -> i32 =
            std::mem::transmute(*uia.vtbl().add(6));
        let mut root_raw: *mut c_void = std::ptr::null_mut();
        if from_hwnd(uia.0, hwnd, &mut root_raw) != 0 || root_raw.is_null() {
            return out;
        }
        let root = ComPtr(root_raw);

        let find_all: extern "system" fn(*mut c_void, i32, *mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*root.vtbl().add(6));
        let mut arr_raw: *mut c_void = std::ptr::null_mut();
        if find_all(root.0, TREE_SCOPE_DESCENDANTS, cond.0, &mut arr_raw) != 0 || arr_raw.is_null()
        {
            return out;
        }
        let arr = ComPtr(arr_raw);

        let get_len: extern "system" fn(*mut c_void, *mut i32) -> i32 =
            std::mem::transmute(*arr.vtbl().add(3));
        let get_el: extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*arr.vtbl().add(4));

        let mut len: i32 = 0;
        if get_len(arr.0, &mut len) != 0 || len <= 0 {
            return out;
        }

        for i in 0..len.min(180) {
            let mut item_raw: *mut c_void = std::ptr::null_mut();
            if get_el(arr.0, i, &mut item_raw) == 0 && !item_raw.is_null() {
                let item = ComPtr(item_raw);
                let aid = get_bstr_prop(&item, 29);
                let cls = get_bstr_prop(&item, 30);
                let name = get_bstr_prop(&item, 23);
                out.push((aid, cls, name, item));
            }
        }
        out
    }

    fn norm_text(s: &str) -> String {
        s.to_ascii_lowercase()
            .replace(['®', '™', '©'], "")
            .replace(".exe", "")
            .replace(".root", "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn score_tray_match(uia_name: &str, app_name: &str, tooltip: &str, exe_stem: &str) -> i32 {
        let u = norm_text(uia_name);
        if u.is_empty() {
            return 0;
        }
        let n = norm_text(app_name);
        let t = norm_text(tooltip);
        let e = norm_text(exe_stem);

        if !n.is_empty() && u == n {
            return 100;
        }
        if !t.is_empty() && u == t {
            return 98;
        }
        if !n.is_empty() && (u.starts_with(&n) || n.starts_with(&u)) {
            return 88;
        }
        if !t.is_empty() && (u.starts_with(&t) || t.starts_with(&u)) {
            return 84;
        }
        if !n.is_empty() && n.len() >= 3 && (u.contains(&n) || n.contains(&u)) {
            return 74;
        }
        if !e.is_empty() && e.len() >= 3 && u.contains(&e) {
            return 62;
        }
        // Coincidencia por palabras compartidas (distingue ej. "Intel Graphics" de "Intel Driver Assistant")
        let n_words: Vec<&str> = n.split(' ').filter(|w| w.len() >= 3).collect();
        if !n_words.is_empty() {
            let hits = n_words.iter().filter(|&&w| u.contains(w)).count();
            if hits == n_words.len() {
                return 80;
            }
            if hits >= 2 {
                return 68 + (hits as i32 * 4);
            }
            if hits == 1 && n_words[0].len() >= 4 && u.contains(n_words[0]) {
                return 55;
            }
        }
        0
    }

    fn find_window_by_class(cls: &str) -> HWND {
        let w = super::to_wide_null(cls);
        unsafe { FindWindowW(w.as_ptr(), std::ptr::null()) }
    }

    /// Invoca el botón real de Windows 11 (`NotifyItemIcon`) en `Shell_TrayWnd` o en el overflow
    /// (`TopLevelWindowForOverflowXamlIsland`):
    /// - `right_click = true` -> `IUIAutomationElement3::ShowContextMenu()` (menú contextual NATIVO real!)
    /// - `right_click = false` -> `IUIAutomationInvokePattern::Invoke()` (clic izquierdo NATIVO real!)
    pub fn trigger_native_notify_icon(
        app_name: &str,
        tooltip: &str,
        exe_name: &str,
        right_click: bool,
    ) -> bool {
        let exe_stem = std::path::Path::new(exe_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(exe_name);

        unsafe {
            let Some((_com, uia, cond)) = create_uia() else {
                return false;
            };

            // 1) Buscar primero en los iconos visibles/promovidos de Shell_TrayWnd (instantáneo, 0 parpadeos)
            let tray_hwnd = find_window_by_class("Shell_TrayWnd");
            let tray_items = find_descendants(&uia, &cond, tray_hwnd);

            let mut best_tray_idx: Option<usize> = None;
            let mut best_tray_score = 0;
            let mut show_hidden_idx: Option<usize> = None;

            for (i, (aid, cls, name, _)) in tray_items.iter().enumerate() {
                if aid == "NotifyItemIcon" {
                    let sc = score_tray_match(name, app_name, tooltip, exe_stem);
                    if sc > best_tray_score {
                        best_tray_score = sc;
                        best_tray_idx = Some(i);
                    }
                } else if aid == "SystemTrayIcon" && cls == "SystemTray.NormalButton" {
                    let nl = name.to_ascii_lowercase();
                    if nl.contains("ocult") || nl.contains("hidden") || nl.contains("overflow") {
                        show_hidden_idx = Some(i);
                    }
                }
            }

            if let Some(idx) = best_tray_idx {
                if best_tray_score >= 55 {
                    let el = &tray_items[idx].3;
                    return if right_click {
                        show_context_menu_element(el)
                    } else {
                        invoke_element(el)
                    };
                }
            }

            // 2) Buscar en el panel de iconos ocultos (TopLevelWindowForOverflowXamlIsland)
            let mut overflow_hwnd = find_window_by_class("TopLevelWindowForOverflowXamlIsland");
            let mut overflow_items = find_descendants(&uia, &cond, overflow_hwnd);
            let mut opened_overflow = false;

            let has_notify_in_overflow = overflow_items
                .iter()
                .any(|(aid, _, _, _)| aid == "NotifyItemIcon");
            if !has_notify_in_overflow {
                if let Some(idx) = show_hidden_idx {
                    if invoke_element(&tray_items[idx].3) {
                        opened_overflow = true;
                        for _ in 0..10 {
                            std::thread::sleep(std::time::Duration::from_millis(35));
                            overflow_hwnd =
                                find_window_by_class("TopLevelWindowForOverflowXamlIsland");
                            if !overflow_hwnd.is_null() {
                                overflow_items = find_descendants(&uia, &cond, overflow_hwnd);
                                if overflow_items
                                    .iter()
                                    .any(|(aid, _, _, _)| aid == "NotifyItemIcon")
                                {
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            let mut best_ov_idx: Option<usize> = None;
            let mut best_ov_score = 0;
            for (i, (aid, _, name, _)) in overflow_items.iter().enumerate() {
                if aid == "NotifyItemIcon" {
                    let sc = score_tray_match(name, app_name, tooltip, exe_stem);
                    if sc > best_ov_score {
                        best_ov_score = sc;
                        best_ov_idx = Some(i);
                    }
                }
            }

            if let Some(idx) = best_ov_idx {
                if best_ov_score >= 55 {
                    let el = &overflow_items[idx].3;
                    let ok = if right_click {
                        show_context_menu_element(el)
                    } else {
                        invoke_element(el)
                    };
                    if !right_click && opened_overflow && !overflow_hwnd.is_null() {
                        ShowWindow(overflow_hwnd, SW_HIDE);
                    }
                    return ok;
                }
            }

            if opened_overflow && !overflow_hwnd.is_null() {
                ShowWindow(overflow_hwnd, SW_HIDE);
            }
            false
        }
    }

    /// Abre el menú contextual nativo o acción nativa de los iconos de sistema de Windows 11
    /// (`overflow` / `network` / `volume` / `notifications`) vía UI Automation.
    pub fn trigger_native_system_icon(kind: &str, right_click: bool) -> bool {
        unsafe {
            let Some((_com, uia, cond)) = create_uia() else {
                return false;
            };
            let tray_hwnd = find_window_by_class("Shell_TrayWnd");
            let tray_items = find_descendants(&uia, &cond, tray_hwnd);

            for (aid, cls, name, el) in &tray_items {
                if aid != "SystemTrayIcon" {
                    continue;
                }
                let nl = name.to_ascii_lowercase();
                let matched = match kind {
                    "overflow" => {
                        cls == "SystemTray.NormalButton"
                            && (nl.contains("ocult")
                                || nl.contains("hidden")
                                || nl.contains("overflow"))
                    }
                    "network" => {
                        nl.starts_with("red")
                            || nl.starts_with("network")
                            || nl.contains("wi-fi")
                            || nl.contains("internet")
                    }
                    "volume" => {
                        nl.starts_with("volumen")
                            || nl.starts_with("volume")
                            || nl.contains("altavoces")
                            || nl.contains("auriculares")
                            || nl.contains("speakers")
                    }
                    "notifications" => {
                        nl.starts_with("notificaciones") || nl.starts_with("notifications")
                    }
                    _ => false,
                };
                if matched {
                    return if right_click {
                        show_context_menu_element(el)
                    } else {
                        invoke_element(el)
                    };
                }
            }
            false
        }
    }
}

/// Activa o abre el menú contextual NATIVO de Windows 11 de un icono de app en la bandeja del sistema.
/// Devuelve `true` si Windows ejecutó la función nativa del icono (`ShowContextMenu` / `Invoke`).
#[cfg(windows)]
pub fn interact_tray_app_native(
    name: &str,
    tooltip: &str,
    exe_name: &str,
    pid: u32,
    exe_path: &str,
    right_click: bool,
) -> Result<bool, String> {
    if uia_tray::trigger_native_notify_icon(name, tooltip, exe_name, right_click) {
        return Ok(true);
    }
    if !right_click {
        activate_tray_app(pid, exe_path)?;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(not(windows))]
pub fn interact_tray_app_native(
    _name: &str,
    _tooltip: &str,
    _exe_name: &str,
    _pid: u32,
    _exe_path: &str,
    _right_click: bool,
) -> Result<bool, String> {
    Ok(false)
}

/// Activa una app de bandeja: si tiene ventana existente la trae al frente; si solo está en bandeja,
/// relanza su ejecutable (single-instance) para abrir su ventana principal.
#[cfg(windows)]
pub fn activate_tray_app(pid: u32, exe_path: &str) -> Result<(), String> {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, SetForegroundWindow,
        ShowWindow, SW_RESTORE, SW_SHOW,
    };

    struct SearchState {
        target_pid: u32,
        found_hwnd: HWND,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
        let st = &mut *(lparam as *mut SearchState);
        let mut wpid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut wpid);
        if wpid == st.target_pid && GetWindowTextLengthW(hwnd) > 0 {
            st.found_hwnd = hwnd;
            return 0;
        }
        1
    }

    let mut st = SearchState {
        target_pid: pid,
        found_hwnd: std::ptr::null_mut(),
    };
    unsafe {
        EnumWindows(Some(enum_cb), &mut st as *mut SearchState as LPARAM);
        if !st.found_hwnd.is_null() {
            if IsIconic(st.found_hwnd) != 0 {
                ShowWindow(st.found_hwnd, SW_RESTORE);
            } else {
                ShowWindow(st.found_hwnd, SW_SHOW);
            }
            SetForegroundWindow(st.found_hwnd);
            return Ok(());
        }
    }

    if !exe_path.trim().is_empty() {
        return windows_tracker::launch_target(exe_path, None);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn activate_tray_app(_pid: u32, _exe_path: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(windows)]
fn send_key_combo(win_modifier: bool, vk: u16) {
    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const VK_LWIN: u16 = 0x5B;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct InputUnion {
        ki: KeybdInput,
        _pad: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        r#type: u32,
        _pad: u32,
        u: InputUnion,
    }

    #[cfg(target_arch = "x86_64")]
    const _: () = assert!(std::mem::size_of::<Input>() == 40);

    #[link(name = "user32")]
    extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
    }

    let make = |code: u16, flags: u32| Input {
        r#type: INPUT_KEYBOARD,
        _pad: 0,
        u: InputUnion {
            ki: KeybdInput {
                w_vk: code,
                w_scan: 0,
                dw_flags: flags,
                time: 0,
                dw_extra_info: 0,
            },
            _pad: [0u8; 8],
        },
    };

    let mut inputs = Vec::with_capacity(4);
    if win_modifier {
        inputs.push(make(VK_LWIN, 0));
    }
    inputs.push(make(vk, 0));
    inputs.push(make(vk, KEYEVENTF_KEYUP));
    if win_modifier {
        inputs.push(make(VK_LWIN, KEYEVENTF_KEYUP));
    }

    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<Input>() as i32,
        );
    }
}

pub fn run_system_tray_action(action: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        match action {
            // Panel Rápido de Windows 11 (Wi-Fi, Bluetooth, Brillo, Audio) -> Win + A
            "quick-settings" => {
                send_key_combo(true, 0x41);
                Ok(())
            }
            // Centro de Notificaciones y Calendario -> Win + N
            "notifications" => {
                send_key_combo(true, 0x4E);
                Ok(())
            }
            // Mostrar / Restaurar escritorio -> Win + D
            "show-desktop" => {
                send_key_combo(true, 0x44);
                Ok(())
            }
            // Alternar silencio del volumen del sistema -> VK_VOLUME_MUTE
            "volume-mute" => {
                send_key_combo(false, 0xAD);
                Ok(())
            }
            // Mezclador de volumen de Windows 11
            "sound-settings" => windows_tracker::launch_target("ms-settings:apps-volume", None),
            // Configuración de red / Wi-Fi
            "network-settings" => windows_tracker::launch_target("ms-settings:network", None),
            // Configuración de Bluetooth
            "bluetooth-settings" => windows_tracker::launch_target("ms-settings:bluetooth", None),
            // Enfocar bandeja de sistema nativa / abrir iconos ocultos -> UIA o Win + B
            "windows-tray" => {
                if !uia_tray::trigger_native_system_icon("overflow", false) {
                    send_key_combo(true, 0x42);
                }
                Ok(())
            }
            // Menús contextuales nativos de Windows 11 en los iconos de sistema
            "network-context" => {
                if !uia_tray::trigger_native_system_icon("network", true) {
                    return windows_tracker::launch_target("ms-settings:network", None);
                }
                Ok(())
            }
            "volume-context" => {
                if !uia_tray::trigger_native_system_icon("volume", true) {
                    send_key_combo(false, 0xAD);
                }
                Ok(())
            }
            "notifications-context" => {
                if !uia_tray::trigger_native_system_icon("notifications", true) {
                    send_key_combo(true, 0x4E);
                }
                Ok(())
            }
            other => Err(format!("Acción de bandeja desconocida: {other}")),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = action;
        Ok(())
    }
}
