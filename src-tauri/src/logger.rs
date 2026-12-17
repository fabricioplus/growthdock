use crate::config;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const MAX_MEMORY_ENTRIES: usize = 350;
const MAX_LOG_FILE_BYTES: u64 = 256 * 1024;

static LOG_BUFFER: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticLogsSnapshot {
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
    let ts = Local::now().format("%H:%M:%S%.3f");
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
        .map(|g| g.iter().cloned().collect())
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
    info("logger", "Historial de diagnóstico limpiado por el usuario");
    Ok(())
}
