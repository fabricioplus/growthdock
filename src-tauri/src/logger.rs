use crate::config;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const MAX_MEMORY_ENTRIES: usize = 350;
const MAX_LOG_FILE_BYTES: u64 = 256 * 1024;

static LOG_BUFFER: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticLogsSnapshot {
    pub enabled: bool,
    pub version: String,
    pub log_path: String,
    pub taskbar_summary: String,
    pub entries: Vec<String>,
}

pub fn log_file_path() -> PathBuf {
    config::app_data_dir().join("growthdock.log")
}

fn buffer() -> &'static Mutex<VecDeque<String>> {
    LOG_BUFFER.get_or_init(|| {
        let mut initial = VecDeque::with_capacity(MAX_MEMORY_ENTRIES);
        // Cargar las últimas líneas existentes del archivo de log para no perder historial entre reinicios
        if let Ok(content) = fs::read_to_string(log_file_path()) {
            let lines: Vec<&str> = content.lines().collect();
            let start = lines.len().saturating_sub(150);
            for line in &lines[start..] {
                initial.push_back((*line).to_string());
            }
        }
        Mutex::new(initial)
    })
}

pub fn write_entry(level: &str, module: &str, msg: &str) {
    if !enabled() || module == "ai" && level == "INFO" {
        return;
    }
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let line = format!("[{ts}] [{level}] [{module}] {msg}");

    if let Ok(mut guard) = buffer().lock() {
        if guard.len() >= MAX_MEMORY_ENTRIES {
            guard.pop_front();
        }
        guard.push_back(line.clone());
    }

    let path = log_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    // Rotar/truncar si supera 256 KB
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_LOG_FILE_BYTES {
            let _ = fs::write(
                &path,
                format!("[{ts}] [INFO] [logger] Log rotado por tamaño\n"),
            );
        }
    }

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{line}");
    }
}

pub fn info(module: &str, msg: impl AsRef<str>) {
    write_entry("INFO", module, msg.as_ref());
}

pub fn warn(module: &str, msg: impl AsRef<str>) {
    write_entry("WARN", module, msg.as_ref());
}

#[allow(dead_code)]
pub fn error(module: &str, msg: impl AsRef<str>) {
    write_entry("ERROR", module, msg.as_ref());
}

pub fn get_entries() -> Vec<String> {
    buffer()
        .lock()
        .map(|g| g.iter().filter(|line| shareable(line)).cloned().collect())
        .unwrap_or_default()
}

pub fn clear_logs() -> Result<(), String> {
    if let Ok(mut guard) = buffer().lock() {
        guard.clear();
    }
    let path = log_file_path();
    if path.exists() {
        fs::write(&path, "").map_err(|e| format!("No se pudo limpiar growthdock.log: {e}"))?;
    }
    Ok(())
}
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

fn marker() -> PathBuf {
    config::app_data_dir().join("diagnostics.state")
}

pub fn set_enabled(value: bool) -> Result<(), String> {
    fs::create_dir_all(config::app_data_dir()).map_err(|e| e.to_string())?;
    fs::write(marker(), if value { "running" } else { "off" }).map_err(|e| e.to_string())?;
    ENABLED.store(value, Ordering::Relaxed);
    if value {
        info(
            "diagnostic",
            format!("Registro activado · versión {}", env!("CARGO_PKG_VERSION")),
        );
    }
    Ok(())
}

pub fn init() {
    let previous = fs::read_to_string(marker()).unwrap_or_default();
    if matches!(previous.as_str(), "on" | "running")
        && set_enabled(true).is_ok()
        && previous == "running"
    {
        warn(
            "diagnostic",
            "La sesión anterior terminó sin cierre normal. Posible fallo o cierre forzado.",
        );
    }
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |details| {
        if enabled() {
            // No tomar el mutex del registro ni guardar el texto del pánico.
            let line = details.location().map(|v| v.line()).unwrap_or_default();
            if let Ok(mut file) = OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_file_path())
            {
                let _ = writeln!(
                    file,
                    "[{}] [ERROR] [diagnostic] Fallo de Rust en línea {line}, versión {}",
                    Local::now().format("%Y-%m-%d %H:%M:%S"),
                    env!("CARGO_PKG_VERSION")
                );
            }
        }
        original(details);
    }));
}

pub fn shutdown() {
    if enabled() {
        let _ = fs::write(marker(), "on");
    }
}

fn shareable(line: &str) -> bool {
    // Solo textos técnicos generados localmente. Los registros de versiones
    // anteriores pueden incluir títulos, ubicaciones o datos de cuentas.
    let Some((_, details)) = line.split_once("] [") else {
        return false;
    };
    let Some((level, event)) = details.split_once("] ") else {
        return false;
    };
    matches!(level, "INFO" | "WARN" | "ERROR")
        && (event.starts_with("[diagnostic] ") || event.starts_with("[focus] "))
}

#[cfg(test)]
mod tests {
    use super::shareable;
    #[test]
    fn only_exposes_controlled_event_types() {
        assert!(shareable("[12:34] [WARN] [focus] Minimizada"));
        assert!(shareable("[12:34] [ERROR] [diagnostic] Cierre inesperado"));
        assert!(!shareable("[12:34] [INFO] [ai] [focus] datos de cuenta"));
        assert!(!shareable("[12:34] [WARN] [weather] ubicación"));
        assert!(!shareable("[12:34] [INFO] [windows] hwnd=1"));
    }
}
