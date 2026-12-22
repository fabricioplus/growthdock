//! Integraciones opcionales. Solo se cambia el archivo de la herramienta al
//! pulsar el botón correspondiente. Nunca se tocan notify ni sus otros hooks.
use crate::config;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{Array, DocumentMut, Item, Table};

pub fn codex_home() -> Option<PathBuf> {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| dirs::home_dir().map(|h| h.join(".codex")))
}

const LIMITS: [&str; 2] = ["five-hour-limit", "weekly-limit"];
fn codex_config() -> Result<PathBuf, String> {
    codex_home()
        .map(|h| h.join("config.toml"))
        .ok_or("No se encontró la carpeta de Codex".into())
}

fn read_config(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn write_config(path: &Path, original: &str, updated: &str) -> Result<(), String> {
    if original == updated {
        return Ok(());
    }
    if path.is_symlink() {
        return Err(
            "El archivo es un enlace. Configura la integración desde la herramienta.".into(),
        );
    }
    if read_config(path)? != original {
        return Err("La configuración cambió. Vuelve a intentarlo.".into());
    }
    config::write_atomic(path, updated)
}

fn status_line(doc: &DocumentMut) -> Option<&Array> {
    doc.get("tui")?.get("status_line")?.as_array()
}
fn codex_backup() -> PathBuf {
    config::app_data_dir().join("codex-status-items.json")
}
pub fn codex_active() -> bool {
    codex_config()
        .and_then(|p| read_config(&p))
        .ok()
        .and_then(|s| s.parse::<DocumentMut>().ok())
        .is_some_and(|doc| {
            status_line(&doc).is_some_and(|line| {
                LIMITS
                    .iter()
                    .all(|key| line.iter().any(|v| v.as_str() == Some(key)))
            })
        })
}

fn edit_codex(path: &Path, backup: &Path, enable: bool) -> Result<(), String> {
    let original = read_config(path)?;
    let mut doc = original
        .parse::<DocumentMut>()
        .map_err(|_| "Codex tiene un TOML inválido. No se modificó.")?;
    let created = status_line(&doc).is_none();
    let mut owned: Vec<String> = match fs::read_to_string(backup) {
        Ok(s) => {
            serde_json::from_str(&s).map_err(|_| "La copia de los campos de Codex es inválida")?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(e) => return Err(e.to_string()),
    };
    if !enable && owned.is_empty() {
        return Err("Los campos ya existían en Codex. Puedes cambiarlos con /statusline.".into());
    }
    if !doc.contains_key("tui") {
        doc["tui"] = Item::Table(Table::new());
    }
    let tui = doc["tui"]
        .as_table_like_mut()
        .ok_or("La sección [tui] no es una tabla.")?;
    if !tui.contains_key("status_line") {
        tui.insert("status_line", toml_edit::value(Array::new()));
    }
    let line = tui
        .get_mut("status_line")
        .and_then(Item::as_array_mut)
        .ok_or("tui.status_line no es una lista.")?;
    if enable {
        for key in LIMITS {
            if !line.iter().any(|v| v.as_str() == Some(key)) {
                line.push(key);
                if !owned.iter().any(|v| v == key) {
                    owned.push(key.into());
                }
            }
        }
        if created {
            owned.push("created".into());
        }
        if !owned.is_empty() {
            config::write_atomic(backup, &json!(owned).to_string())?;
        }
    } else {
        line.retain(|v| {
            !v.as_str()
                .is_some_and(|k| LIMITS.contains(&k) && owned.iter().any(|v| v == k))
        });
        if line.is_empty() && owned.iter().any(|v| v == "created") {
            tui.remove("status_line");
        }
    }
    write_config(path, &original, &doc.to_string())?;
    if !enable {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}

fn agy_config() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|p| p.join(".gemini/antigravity-cli/settings.json"))
        .ok_or("No se detectó tu carpeta personal".into())
}

fn is_ours(v: &Value) -> bool {
    v.pointer("/statusLine/command")
        .and_then(Value::as_str)
        .is_some_and(|cmd| cmd.ends_with(" --antigravity-statusline"))
}
pub fn agy_installed() -> bool {
    agy_config()
        .and_then(|p| read_config(&p))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .is_some_and(|v| {
            is_ours(&v) && v.pointer("/statusLine/enabled").and_then(Value::as_bool) != Some(false)
        })
}

fn edit_agy(path: &Path, enable: bool) -> Result<(), String> {
    let original = read_config(path)?;
    let mut data: Value = if original.is_empty() {
        json!({})
    } else {
        serde_json::from_str(&original).map_err(|_| "El JSON de Antigravity es inválido.")?
    };
    if !data.is_object() {
        return Err("Se esperaba un objeto en settings.json".into());
    }
    if enable {
        if data.get("statusLine").is_some() && !is_ours(&data) {
            return Err(
                "Antigravity ya tiene otra barra personalizada. Se conservó sin cambios.".into(),
            );
        }
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        data["statusLine"] = json!({"type":"command","command":format!("\"{}\" --antigravity-statusline",exe.display()),"stack_with_default":true});
    } else if is_ours(&data) {
        if let Some(obj) = data.as_object_mut() {
            obj.remove("statusLine");
        }
    } else {
        return Ok(());
    }
    write_config(
        path,
        &original,
        &serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?,
    )
}

pub fn edit(provider: &str, enable: bool) -> Result<(), String> {
    match provider {
        "codex" => edit_codex(&codex_config()?, &codex_backup(), enable),
        "antigravity" => edit_agy(&agy_config()?, enable),
        _ => Err("Integración desconocida".into()),
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reading {
    pub used: f64,
    pub hours: u32,
    pub reset: Option<DateTime<Utc>>,
}

pub fn record(
    subs: &mut [config::AiSubscription],
    provider: &str,
    mut entries: Vec<Reading>,
) -> Result<(), String> {
    if !matches!(provider, "gemini-chat" | "antigravity") || entries.is_empty() || entries.len() > 2
    {
        return Err("Elige uno o dos periodos de Google".into());
    }
    entries.sort_by_key(|v| v.hours);
    let now = Utc::now();
    let mut windows = Vec::new();
    for entry in entries {
        if !matches!(entry.hours, 5 | 168)
            || !(0.0..=100.0).contains(&entry.used)
            || entry.reset.is_some_and(|t| t <= now)
            || windows
                .iter()
                .any(|w: &config::UsageWindow| w.cycle_hours == entry.hours as f64)
        {
            return Err("Revisa el porcentaje, los periodos y las fechas de reinicio.".into());
        }
        let mut window = config::ai_window(entry.hours as f64);
        window.used = entry.used;
        window.next_reset_at = entry.reset.map(|t| t.to_rfc3339()).unwrap_or_default();
        window.auto_reset = false;
        windows.push(window);
    }
    let sub = subs
        .iter_mut()
        .find(|s| s.provider == provider && s.enabled)
        .ok_or("Medidor inactivo")?;
    let mut windows = windows.into_iter();
    sub.primary_window = windows.next().ok_or("Falta la cuota")?;
    sub.secondary_window = windows.next();
    sub.measured_at = Some(now.to_rfc3339());
    sub.measurement_source = "manual".into();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codex_keeps_user_fields_and_other_edits() {
        let tmp = std::env::temp_dir().join(config::new_id());
        let conf = tmp.join("config.toml");
        let backup = tmp.join("owners.json");
        let original =
            "notify = ['my-app']\n[tui]\nstatus_line = ['model', 'weekly-limit'] # keep\n";
        config::write_atomic(&conf, original).unwrap();
        edit_codex(&conf, &backup, true).unwrap();
        edit_codex(&conf, &backup, true).unwrap();
        let updated = read_config(&conf).unwrap();
        assert_eq!(updated.matches("five-hour-limit").count(), 1);
        fs::write(&conf, format!("{updated}animations = false\n")).unwrap();
        edit_codex(&conf, &backup, false).unwrap();
        let after = read_config(&conf).unwrap();
        assert!(
            after.contains("weekly-limit")
                && after.contains("my-app")
                && after.contains("# keep")
                && after.contains("animations")
        );
        assert!(!after.contains("five-hour-limit"));
        fs::write(&conf, "[broken").unwrap();
        assert!(edit_codex(&conf, &backup, true).is_err());
        assert_eq!(read_config(&conf).unwrap(), "[broken");
        fs::remove_file(conf).unwrap();
        fs::remove_dir(tmp).unwrap();
    }
    #[test]
    fn manual_periods_are_independent() {
        let mut subs = config::default_subscriptions();
        let entry = |hours, used| Reading {
            hours,
            used,
            reset: None,
        };
        assert!(record(&mut subs, "codex", vec![entry(5, 10.)]).is_err());
        assert!(record(&mut subs, "antigravity", vec![entry(5, 111.)]).is_err());
        assert!(record(&mut subs, "antigravity", vec![entry(5, 10.), entry(5, 22.)]).is_err());
        record(
            &mut subs,
            "antigravity",
            vec![entry(168, 21.), entry(5, 22.)],
        )
        .unwrap();
        let agy = subs.iter().find(|s| s.provider == "antigravity").unwrap();
        assert_eq!(agy.primary_window.used, 22.);
        assert_eq!(agy.secondary_window.as_ref().unwrap().used, 21.);
        assert!(subs
            .iter()
            .find(|s| s.provider == "gemini-chat")
            .unwrap()
            .measured_at
            .is_none());
    }
}
