use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevPortEntry {
    pub port: u16,
    pub protocol: String,
    pub local_addr: String,
    pub pid: u32,
    pub process_name: String,
    pub exe_path: String,
    pub parent_name: Option<String>,
    pub command_hint: Option<String>,
    pub is_dev: bool,
    pub url: String,
}

const SYSTEM_PROCESS_EXCLUSIONS: &[&str] = &[
    "system",
    "idle",
    "svchost.exe",
    "lsass.exe",
    "wininit.exe",
    "services.exe",
    "spoolsv.exe",
    "csrss.exe",
    "smss.exe",
    "winlogon.exe",
    "searchhost.exe",
    "searchindexer.exe",
    "dashost.exe",
    "fontdrvhost.exe",
    "dwm.exe",
    "explorer.exe",
    "sihost.exe",
    "taskhostw.exe",
    "runtimebroker.exe",
    "growthdock.exe",
];

const KNOWN_DEV_PROCESSES: &[&str] = &[
    "node.exe",
    "bun.exe",
    "deno.exe",
    "python.exe",
    "pythonw.exe",
    "python3.exe",
    "uv.exe",
    "uvicorn.exe",
    "php.exe",
    "php-cgi.exe",
    "ruby.exe",
    "java.exe",
    "javaw.exe",
    "dotnet.exe",
    "go.exe",
    "cargo.exe",
    "rustc.exe",
    "trunk.exe",
    "esbuild.exe",
    "vite.exe",
    "caddy.exe",
    "nginx.exe",
    "httpd.exe",
    "postgres.exe",
    "mysqld.exe",
    "mariadbd.exe",
    "mongod.exe",
    "redis-server.exe",
    "docker.exe",
    "com.docker.backend.exe",
    "wslrelay.exe",
    "air.exe",
    "elixir.exe",
    "erl.exe",
    "dart.exe",
    "flutter.exe",
    "hugo.exe",
    "jekyll.exe",
    "ngrok.exe",
    "cloudflared.exe",
];

const KNOWN_DEV_PARENTS: &[&str] = &[
    "windsurf.exe",
    "code.exe",
    "code - insiders.exe",
    "cursor.exe",
    "antigravity.exe",
    "windowsterminal.exe",
    "powershell.exe",
    "pwsh.exe",
    "cmd.exe",
    "bash.exe",
    "mintty.exe",
    "wezterm-gui.exe",
    "alacritty.exe",
    "wt.exe",
    "idea64.exe",
    "webstorm64.exe",
    "pycharm64.exe",
    "zed.exe",
];

fn is_protected_system_process(lower_name: &str) -> bool {
    SYSTEM_PROCESS_EXCLUSIONS.contains(&lower_name)
}

fn friendly_parent_label(lower_name: &str) -> Option<String> {
    let label = match lower_name {
        "windsurf.exe" => "Windsurf",
        "code.exe" | "code - insiders.exe" => "VS Code",
        "cursor.exe" => "Cursor",
        "antigravity.exe" => "Antigravity",
        "windowsterminal.exe" | "wt.exe" => "Windows Terminal",
        "powershell.exe" | "pwsh.exe" => "PowerShell",
        "cmd.exe" => "CMD",
        "bash.exe" | "mintty.exe" => "Git Bash",
        "webstorm64.exe" => "WebStorm",
        "idea64.exe" => "IntelliJ IDEA",
        "pycharm64.exe" => "PyCharm",
        "zed.exe" => "Zed",
        "node.exe" => "Node / npm",
        _ => return None,
    };
    Some(label.to_string())
}

#[cfg(windows)]
fn query_process_image_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    if pid == 0 || pid == 4 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok != 0 && len > 0 {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        } else {
            None
        }
    }
}

/// Lee de forma segura (solo procesos del mismo usuario) la línea de comandos desde el PEB
/// vía `NtQueryInformationProcess` + `ReadProcessMemory` (0 subprocesses, 0 consolas).
#[cfg(windows)]
fn query_process_command_line(pid: u32) -> Option<String> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::OpenProcess;

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_VM_READ: u32 = 0x0010;
    const PROCESS_BASIC_INFORMATION_CLASS: u32 = 0;

    #[repr(C)]
    struct ProcessBasicInformation {
        reserved1: *mut c_void,
        peb_base_address: usize,
        reserved2: [*mut c_void; 2],
        unique_process_id: usize,
        reserved3: *mut c_void,
    }

    #[repr(C)]
    struct UnicodeString64 {
        length: u16,
        maximum_length: u16,
        _pad: u32,
        buffer: usize,
    }

    #[link(name = "ntdll")]
    extern "system" {
        fn NtQueryInformationProcess(
            process_handle: *mut c_void,
            process_information_class: u32,
            process_information: *mut c_void,
            process_information_length: u32,
            return_length: *mut u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn ReadProcessMemory(
            h_process: *mut c_void,
            lp_base_address: *const c_void,
            lp_buffer: *mut c_void,
            n_size: usize,
            lp_number_of_bytes_read: *mut usize,
        ) -> i32;
    }

    if pid <= 4 {
        return None;
    }

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid);
        if handle.is_null() {
            return None;
        }

        let result = (|| -> Option<String> {
            let mut pbi = ProcessBasicInformation {
                reserved1: std::ptr::null_mut(),
                peb_base_address: 0,
                reserved2: [std::ptr::null_mut(); 2],
                unique_process_id: 0,
                reserved3: std::ptr::null_mut(),
            };
            let mut ret_len: u32 = 0;
            let status = NtQueryInformationProcess(
                handle,
                PROCESS_BASIC_INFORMATION_CLASS,
                &mut pbi as *mut _ as *mut c_void,
                std::mem::size_of::<ProcessBasicInformation>() as u32,
                &mut ret_len,
            );
            if status != 0 || pbi.peb_base_address == 0 {
                return None;
            }

            // En Windows x64: PEB + 0x20 -> pointer a RTL_USER_PROCESS_PARAMETERS
            let mut proc_params_addr: usize = 0;
            let mut bytes_read: usize = 0;
            if ReadProcessMemory(
                handle,
                (pbi.peb_base_address + 0x20) as *const c_void,
                &mut proc_params_addr as *mut usize as *mut c_void,
                std::mem::size_of::<usize>(),
                &mut bytes_read,
            ) == 0
                || proc_params_addr == 0
            {
                return None;
            }

            // En RTL_USER_PROCESS_PARAMETERS (x64): offset 0x70 -> CommandLine (UNICODE_STRING)
            let mut cmd_us = UnicodeString64 {
                length: 0,
                maximum_length: 0,
                _pad: 0,
                buffer: 0,
            };
            if ReadProcessMemory(
                handle,
                (proc_params_addr + 0x70) as *const c_void,
                &mut cmd_us as *mut UnicodeString64 as *mut c_void,
                std::mem::size_of::<UnicodeString64>(),
                &mut bytes_read,
            ) == 0
                || cmd_us.length == 0
                || cmd_us.buffer == 0
            {
                return None;
            }

            let byte_len = (cmd_us.length as usize).min(1024);
            let u16_len = byte_len / 2;
            let mut buf = vec![0u16; u16_len];
            if ReadProcessMemory(
                handle,
                cmd_us.buffer as *const c_void,
                buf.as_mut_ptr() as *mut c_void,
                u16_len * 2,
                &mut bytes_read,
            ) == 0
            {
                return None;
            }

            let raw = String::from_utf16_lossy(&buf).trim().to_string();
            if raw.is_empty() {
                None
            } else {
                Some(raw)
            }
        })();

        CloseHandle(handle);
        result
    }
}

fn summarize_command_hint(raw_cmd: &str, exe_name: &str) -> Option<String> {
    let trimmed = raw_cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();

    // Detectar frameworks/scripts conocidos + carpeta del proyecto si está presente
    let fw = if lower.contains("next") && (lower.contains("dev") || lower.contains("start-server"))
    {
        Some("Next.js")
    } else if lower.contains("vite") {
        Some("Vite")
    } else if lower.contains("astro") {
        Some("Astro")
    } else if lower.contains("nuxt") {
        Some("Nuxt")
    } else if lower.contains("webpack") {
        Some("Webpack")
    } else if lower.contains("turbo") {
        Some("Turborepo")
    } else if lower.contains("uvicorn") {
        Some("Uvicorn / FastAPI")
    } else if lower.contains("flask") {
        Some("Flask")
    } else if lower.contains("manage.py") && lower.contains("runserver") {
        Some("Django")
    } else if lower.contains("streamlit") {
        Some("Streamlit")
    } else if lower.contains("artisan") && lower.contains("serve") {
        Some("Laravel")
    } else if lower.contains("nodemon") {
        Some("Nodemon")
    } else if lower.contains("tsx") || lower.contains("ts-node") {
        Some("TypeScript Dev")
    } else if lower.contains("storybook") {
        Some("Storybook")
    } else if lower.contains("prisma") {
        Some("Prisma Studio")
    } else if lower.contains("expo") || lower.contains("metro") {
        Some("Expo / Metro")
    } else {
        None
    };

    // Buscar un fragmento legible de ruta de proyecto si existe (ej. "...\MiProyecto\node_modules\...")
    let project = trimmed.split_whitespace().find_map(|tok| {
        let clean = tok.trim_matches('"').trim_matches('\'');
        let lower_tok = clean.to_ascii_lowercase();
        if let Some(idx) = lower_tok.find("\\node_modules\\") {
            let before = &clean[..idx];
            return before
                .rsplit(['\\', '/'])
                .next()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
        }
        None
    });

    match (fw, project) {
        (Some(f), Some(p)) => Some(format!("{f} · {p}")),
        (Some(f), None) => Some(f.to_string()),
        (None, Some(p)) => Some(p),
        (None, None) => {
            // Quitar el primer argumento si es igual al ejecutable y truncar limpio
            let mut rest = trimmed;
            if rest.starts_with('"') {
                if let Some(end_q) = rest[1..].find('"') {
                    rest = rest[end_q + 2..].trim();
                }
            } else if let Some(sp) = rest.find(' ') {
                let first = &rest[..sp];
                if first
                    .to_ascii_lowercase()
                    .ends_with(&exe_name.to_ascii_lowercase())
                {
                    rest = rest[sp + 1..].trim();
                }
            }
            if rest.is_empty() {
                None
            } else {
                let compact: String = rest.chars().take(72).collect();
                Some(compact)
            }
        }
    }
}

#[cfg(windows)]
pub(crate) fn snapshot_process_map() -> HashMap<u32, (String, u32)> {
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

    let mut map = HashMap::new();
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
                let name = String::from_utf16_lossy(&entry.sz_exe_file[..nul]);
                map.insert(entry.th32_process_id, (name, entry.th32_parent_process_id));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap as _);
    }
    map
}

#[cfg(windows)]
fn resolve_ide_or_parent(
    pid: u32,
    proc_map: &HashMap<u32, (String, u32)>,
) -> (Option<String>, bool) {
    let mut current = pid;
    let mut direct_parent_label: Option<String> = None;
    let mut from_dev_parent = false;
    let mut visited = HashSet::new();

    for depth in 0..8 {
        if !visited.insert(current) {
            break;
        }
        let Some((_, ppid)) = proc_map.get(&current) else {
            break;
        };
        if *ppid == 0 || *ppid == current {
            break;
        }
        let Some((pname, _)) = proc_map.get(ppid) else {
            break;
        };
        let lower = pname.to_ascii_lowercase();
        if KNOWN_DEV_PARENTS.iter().any(|&p| lower == p) {
            from_dev_parent = true;
            // Priorizar el IDE/terminal más descriptivo (Windsurf/VS Code/Cursor/Antigravity sobre cmd/powershell)
            if let Some(lbl) = friendly_parent_label(&lower) {
                if matches!(
                    lower.as_str(),
                    "windsurf.exe"
                        | "code.exe"
                        | "code - insiders.exe"
                        | "cursor.exe"
                        | "antigravity.exe"
                        | "webstorm64.exe"
                        | "idea64.exe"
                        | "pycharm64.exe"
                        | "zed.exe"
                ) {
                    return (Some(lbl), true);
                }
                if direct_parent_label.is_none() {
                    direct_parent_label = Some(lbl);
                }
            }
        } else if depth == 0 && direct_parent_label.is_none() {
            if let Some(lbl) = friendly_parent_label(&lower) {
                direct_parent_label = Some(lbl);
            }
        }
        current = *ppid;
    }

    (direct_parent_label, from_dev_parent)
}

#[cfg(windows)]
pub fn list_listening_ports(include_all: bool) -> Vec<DevPortEntry> {
    use std::ffi::c_void;

    const AF_INET: u32 = 2;
    const AF_INET6: u32 = 23;
    const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcpRowOwnerPid {
        dw_state: u32,
        dw_local_addr: u32,
        dw_local_port: u32,
        dw_remote_addr: u32,
        dw_remote_port: u32,
        dw_owning_pid: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcp6RowOwnerPid {
        uc_local_addr: [u8; 16],
        dw_local_scope_id: u32,
        dw_local_port: u32,
        uc_remote_addr: [u8; 16],
        dw_remote_scope_id: u32,
        dw_remote_port: u32,
        dw_state: u32,
        dw_owning_pid: u32,
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedTcpTable(
            p_tcp_table: *mut c_void,
            pdw_size: *mut u32,
            b_order: i32,
            ul_af: u32,
            table_class: u32,
            reserved: u32,
        ) -> u32;
    }

    let mut raw_listeners: Vec<(u16, String, String, u32)> = Vec::new();

    // 1) IPv4 Listeners
    unsafe {
        let mut size: u32 = 0;
        let ret = GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            1,
            AF_INET,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if (ret == ERROR_INSUFFICIENT_BUFFER || ret == 0) && size >= 4 {
            let mut buf = vec![0u8; size as usize + 64];
            let mut sz = buf.len() as u32;
            if GetExtendedTcpTable(
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
                1,
                AF_INET,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            ) == 0
            {
                let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
                let row_size = std::mem::size_of::<MibTcpRowOwnerPid>();
                for i in 0..count {
                    let offset = 4 + i * row_size;
                    if offset + row_size > buf.len() {
                        break;
                    }
                    let row = std::ptr::read_unaligned(
                        buf.as_ptr().add(offset) as *const MibTcpRowOwnerPid
                    );
                    let port = u16::from_be((row.dw_local_port & 0xFFFF) as u16);
                    if port == 0 {
                        continue;
                    }
                    let ip_bytes = row.dw_local_addr.to_ne_bytes();
                    let addr = format!(
                        "{}.{}.{}.{}",
                        ip_bytes[0], ip_bytes[1], ip_bytes[2], ip_bytes[3]
                    );
                    raw_listeners.push((port, "TCP".to_string(), addr, row.dw_owning_pid));
                }
            }
        }
    }

    // 2) IPv6 Listeners (Vite / Next.js / Node suelen escuchar en [::1] o [::])
    unsafe {
        let mut size: u32 = 0;
        let ret = GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            1,
            AF_INET6,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        );
        if (ret == ERROR_INSUFFICIENT_BUFFER || ret == 0) && size >= 4 {
            let mut buf = vec![0u8; size as usize + 64];
            let mut sz = buf.len() as u32;
            if GetExtendedTcpTable(
                buf.as_mut_ptr() as *mut c_void,
                &mut sz,
                1,
                AF_INET6,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            ) == 0
            {
                let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
                let row_size = std::mem::size_of::<MibTcp6RowOwnerPid>();
                for i in 0..count {
                    let offset = 4 + i * row_size;
                    if offset + row_size > buf.len() {
                        break;
                    }
                    let row = std::ptr::read_unaligned(
                        buf.as_ptr().add(offset) as *const MibTcp6RowOwnerPid
                    );
                    let port = u16::from_be((row.dw_local_port & 0xFFFF) as u16);
                    if port == 0 {
                        continue;
                    }
                    let addr = if row.uc_local_addr == [0u8; 16] {
                        "::".to_string()
                    } else if row.uc_local_addr[..15] == [0u8; 15] && row.uc_local_addr[15] == 1 {
                        "::1".to_string()
                    } else {
                        "IPv6".to_string()
                    };
                    raw_listeners.push((port, "TCP6".to_string(), addr, row.dw_owning_pid));
                }
            }
        }
    }

    let proc_map = snapshot_process_map();
    let mut seen_port_pid: HashSet<(u16, u32)> = HashSet::new();
    let mut cmd_cache: HashMap<u32, Option<String>> = HashMap::new();
    let mut path_cache: HashMap<u32, String> = HashMap::new();
    let mut entries: Vec<DevPortEntry> = Vec::new();

    for (port, protocol, local_addr, pid) in raw_listeners {
        if pid == 0 || pid == 4 || !seen_port_pid.insert((port, pid)) {
            continue;
        }
        let proc_name = proc_map
            .get(&pid)
            .map(|(n, _)| n.clone())
            .unwrap_or_else(|| format!("PID {pid}"));
        let lower_name = proc_name.to_ascii_lowercase();

        if is_protected_system_process(&lower_name) {
            continue;
        }

        let (parent_name, from_dev_parent) = resolve_ide_or_parent(pid, &proc_map);
        let is_known_dev_proc = KNOWN_DEV_PROCESSES.iter().any(|&d| lower_name == d);
        let is_common_dev_port = matches!(
            port,
            80 | 443
                | 1420
                | 3000..=3099
                | 4000..=4599
                | 5000..=5999
                | 6000..=6999
                | 7000..=7999
                | 8000..=8999
                | 9000..=9999
                | 27017
        );

        let is_dev = is_known_dev_proc
            || (from_dev_parent && (1024..49152).contains(&port))
            || (is_common_dev_port && port >= 1024);

        if !include_all && !is_dev {
            continue;
        }

        // Evitar ruido de puertos efímeros internos (>49151) en modo Dev salvo procesos dev conocidos con comando
        if !include_all && port >= 49152 && !is_known_dev_proc {
            continue;
        }

        let exe_path = path_cache
            .entry(pid)
            .or_insert_with(|| query_process_image_path(pid).unwrap_or_default())
            .clone();

        let command_hint = cmd_cache
            .entry(pid)
            .or_insert_with(|| {
                query_process_command_line(pid)
                    .and_then(|raw| summarize_command_hint(&raw, &proc_name))
            })
            .clone();

        // Excluir procesos internos de electron/LSP de los propios IDEs cuando están en puertos efímeros
        if !include_all && port >= 49152 {
            let hint_l = command_hint.as_deref().unwrap_or("").to_ascii_lowercase();
            if hint_l.contains("language_server")
                || hint_l.contains("lsp")
                || hint_l.contains("extensionhost")
                || hint_l.contains("tsserver")
                || hint_l.contains("mcp")
            {
                continue;
            }
        }

        let url = format!("http://localhost:{port}");

        entries.push(DevPortEntry {
            port,
            protocol,
            local_addr,
            pid,
            process_name: proc_name,
            exe_path,
            parent_name,
            command_hint,
            is_dev,
            url,
        });
    }

    // Ordenar: primero los procesos Dev activos, y luego por puerto ascendente
    entries.sort_by(|a, b| b.is_dev.cmp(&a.is_dev).then_with(|| a.port.cmp(&b.port)));
    entries
}

#[cfg(not(windows))]
pub fn list_listening_ports(_include_all: bool) -> Vec<DevPortEntry> {
    Vec::new()
}

#[cfg(windows)]
pub fn kill_port_process(pid: u32) -> Result<(), String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    if pid <= 4 || pid == std::process::id() {
        return Err("No se puede detener un proceso crítico del sistema".to_string());
    }

    let proc_map = snapshot_process_map();
    if let Some((name, _)) = proc_map.get(&pid) {
        if is_protected_system_process(&name.to_ascii_lowercase()) {
            return Err(format!("Proceso del sistema protegido: {name}"));
        }
    }

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if handle.is_null() {
            return Err(format!("Sin permisos para detener PID {pid}"));
        }
        let ok = TerminateProcess(handle, 1);
        CloseHandle(handle);
        if ok == 0 {
            return Err(format!("Windows no pudo terminar el proceso PID {pid}"));
        }
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn kill_port_process(_pid: u32) -> Result<(), String> {
    Err("Solo disponible en Windows".to_string())
}
