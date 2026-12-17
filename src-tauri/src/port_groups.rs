use crate::dev_ports::DevPortEntry;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize, Debug, Eq, Hash, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub pid: u32,
    pub port: u16,
    pub started_at: String,
}

fn runtime(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "node.exe"
            | "bun.exe"
            | "deno.exe"
            | "python.exe"
            | "python3.exe"
            | "pythonw.exe"
            | "uv.exe"
            | "uvicorn.exe"
            | "php.exe"
            | "ruby.exe"
            | "dotnet.exe"
            | "cargo.exe"
            | "vite.exe"
            | "esbuild.exe"
            | "java.exe"
            | "go.exe"
            | "dart.exe"
    )
}

fn group_root(
    pid: u32,
    map: &HashMap<u32, (String, u32)>,
    mut created: impl FnMut(u32) -> Option<u64>,
) -> u32 {
    // No cruzar terminales o editores compartidos por proyectos independientes.
    let mut current = pid;
    for _ in 0..8 {
        let Some((name, parent)) = map.get(&current) else {
            break;
        };
        if !runtime(name) || !map.get(parent).is_some_and(|(n, _)| runtime(n)) {
            break;
        }
        match (created(current), created(*parent)) {
            (Some(child), Some(start)) if start < child => current = *parent,
            _ => break,
        }
    }
    current
}

#[cfg(windows)]
mod win {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, FILETIME, HANDLE},
        System::{
            Services::*,
            Threading::{
                GetProcessTimes, OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION,
                PROCESS_TERMINATE,
            },
        },
    };

    struct Process(HANDLE);
    impl Drop for Process {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
    impl Process {
        fn open(pid: u32, access: u32) -> Option<Self> {
            let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | access, 0, pid) };
            (!h.is_null()).then(|| Self(h))
        }
        fn created(&self) -> Option<u64> {
            unsafe {
                let mut time: FILETIME = std::mem::zeroed();
                let (mut end, mut kernel, mut user) = (time, time, time);
                (GetProcessTimes(self.0, &mut time, &mut end, &mut kernel, &mut user) != 0)
                    .then_some(((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64)
            }
        }
    }

    fn services() -> Option<HashMap<u32, Vec<String>>> {
        use std::ptr::null;
        let mut result = HashMap::<u32, Vec<String>>::new();
        unsafe {
            let scm = OpenSCManagerW(null(), null(), SC_MANAGER_ENUMERATE_SERVICE);
            if scm.is_null() {
                return None;
            }
            // El tamaño máximo de una página de EnumServicesStatusExW es 256 KiB.
            let mut buf = vec![0usize; (256 * 1024) / size_of::<usize>()];
            let (mut needed, mut count, mut resume) = (0, 0, 0);
            let ok = EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buf.as_mut_ptr().cast(),
                std::mem::size_of_val(buf.as_slice()) as u32,
                &mut needed,
                &mut count,
                &mut resume,
                null(),
            );
            CloseServiceHandle(scm);
            if ok == 0 {
                return None;
            }
            for row in std::slice::from_raw_parts(
                buf.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(),
                count as usize,
            ) {
                let pid = row.ServiceStatusProcess.dwProcessId;
                if pid == 0 || row.lpDisplayName.is_null() {
                    continue;
                }
                let mut n = 0;
                while n < 256 && *row.lpDisplayName.add(n) != 0 {
                    n += 1;
                }
                let display =
                    String::from_utf16_lossy(std::slice::from_raw_parts(row.lpDisplayName, n));
                result.entry(pid).or_default().push(display);
            }
        }
        Some(result)
    }

    pub fn enrich(entries: &mut [DevPortEntry], map: &HashMap<u32, (String, u32)>) {
        let managed = services();
        let mut cache = HashMap::new();
        let mut created = |id| {
            *cache
                .entry(id)
                .or_insert_with(|| Process::open(id, 0)?.created())
        };
        for e in entries {
            e.started_at = created(e.pid).map(|v| v.to_string()).unwrap_or_default();
            e.service_name = managed
                .as_ref()
                .and_then(|m| m.get(&e.pid))
                .map(|s| s.join(" · "));
            e.group_pid = group_root(e.pid, map, &mut created);
            e.can_stop = managed.is_some()
                && e.service_name.is_none()
                && !e.started_at.is_empty()
                && e.pid > 4
                && e.pid != std::process::id()
                && e.is_dev
                && (runtime(&e.process_name)
                    || matches!(
                        e.process_name.to_ascii_lowercase().as_str(),
                        "trunk.exe" | "hugo.exe" | "jekyll.exe" | "ngrok.exe" | "flutter.exe"
                    ));
        }
    }
    pub fn stop(requests: Vec<Endpoint>) -> Result<usize, String> {
        let live = crate::dev_ports::list_listening_ports(true, true);
        let pids = validate_group(&requests, &live)?;
        // Retener todos los handles, verificando creación antes de detener el primero.
        let mut handles = Vec::new();
        for (pid, stamp) in pids {
            let proc = Process::open(pid, PROCESS_TERMINATE)
                .ok_or_else(|| format!("No se puede detener el PID {pid}."))?;
            if proc.created().map(|v| v.to_string()).as_ref() != Some(&stamp) {
                return Err("El proceso cambió. Actualiza la lista.".into());
            }
            handles.push(proc);
        }
        let mut stopped = 0;
        for proc in &handles {
            if unsafe { TerminateProcess(proc.0, 1) } != 0 {
                stopped += 1;
            }
        }
        if stopped != handles.len() {
            return Err(format!(
                "Se detuvieron {stopped} de {} procesos. Revisa la lista.",
                handles.len()
            ));
        }
        Ok(stopped)
    }
}
#[cfg(windows)]
pub use win::{enrich, stop};

#[cfg(not(windows))]
pub fn stop(_requests: Vec<Endpoint>) -> Result<usize, String> {
    Err("Solo disponible en Windows.".into())
}

fn validate_group(
    requests: &[Endpoint],
    live: &[DevPortEntry],
) -> Result<HashMap<u32, String>, String> {
    let Some(first) = requests.first() else {
        return Err("Grupo vacío.".into());
    };
    let stale = "El grupo o sus puertos cambiaron. Actualiza la lista antes de detenerlo.";
    let Some(seed) = live.iter().find(|e| e.pid == first.pid) else {
        return Err(stale.into());
    };
    let mut pids = HashMap::new();
    let mut expected = HashSet::new();
    for e in live.iter().filter(|e| e.group_pid == seed.group_pid) {
        if !e.can_stop || e.started_at.is_empty() {
            return Err("Hay procesos protegidos en este grupo.".into());
        }
        pids.insert(e.pid, e.started_at.clone());
        expected.insert(Endpoint {
            pid: e.pid,
            port: e.port,
            started_at: e.started_at.clone(),
        });
    }
    if requests.len() != expected.len() || requests.iter().any(|v| !expected.remove(v)) {
        return Err(stale.into());
    }
    Ok(pids)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_only_related_runtimes() {
        let map = HashMap::from([
            (5, ("Code.exe".into(), 0)),
            (6, ("node.exe".into(), 5)),
            (7, ("node.exe".into(), 6)),
            (8, ("python.exe".into(), 5)),
        ]);
        assert_eq!(group_root(7, &map, |p| Some(p as u64)), 6);
        assert_eq!(group_root(8, &map, |p| Some(p as u64)), 8);
        assert_eq!(group_root(7, &map, |p| Some(100 - p as u64)), 7);
    }
    #[test]
    fn verifies_ports_identity_and_services_before_stopping() {
        let row = |pid, port| DevPortEntry {
            pid,
            port,
            started_at: "1234".into(),
            group_pid: 42,
            can_stop: true,
            ..Default::default()
        };
        let mut live = vec![row(21, 3000), row(21, 3001), row(22, 3010)];
        let mut req = live
            .iter()
            .map(|e| Endpoint {
                pid: e.pid,
                port: e.port,
                started_at: e.started_at.clone(),
            })
            .collect::<Vec<_>>();
        assert_eq!(validate_group(&req, &live).unwrap().len(), 2);
        assert!(validate_group(&req[..2], &live).is_err());
        req[0].started_at = "4321".into();
        assert!(validate_group(&req, &live).is_err());
        req[0].started_at = "1234".into();
        live[1].can_stop = false;
        assert!(validate_group(&req, &live).is_err());
        live[1].can_stop = true;
        live[2].group_pid = 43;
        assert!(validate_group(&req, &live).is_err());
    }
}
