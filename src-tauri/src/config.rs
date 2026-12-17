use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DockPosition {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DockTheme {
    #[default]
    ObsidianGlass,
    NexusDark,
    FrostedAero,
    CyberNeon,
    MinimalOutline,
    MinimalMono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DockletTheme {
    #[default]
    FollowIcons,
    Original,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum WindowGroupingMode {
    /// Apila todas las ventanas de la misma app sobre un único icono (popover al pasar el cursor)
    #[default]
    Stacked,
    /// Muestra un icono independiente por cada ventana abierta
    Separate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AiDockletStyle {
    /// Estilo 1: tarjetas horizontales lado a lado
    Cards,
    /// Estilo 2: compacto en 1 sola columna × 3 filas (Codex, Claude, Gemini)
    #[default]
    CompactStack,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DockItemKind {
    App,
    Folder,
    Url,
    Separator,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockItem {
    pub id: String,
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub args: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    pub kind: DockItemKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockSettings {
    #[serde(default)]
    pub position: DockPosition,
    #[serde(default)]
    pub theme: DockTheme,
    #[serde(default = "default_icon_theme")]
    pub icon_theme: String,
    #[serde(default)]
    pub docklet_theme: DockletTheme,
    #[serde(default = "default_cyber_neon_color")]
    pub cyber_neon_color: String,
    #[serde(default = "default_icon_size")]
    pub icon_size: u32,
    #[serde(default = "default_magnification")]
    pub magnification: f32,
    #[serde(default = "default_magnification_radius")]
    pub magnification_radius: f32,
    #[serde(default)]
    pub auto_hide: bool,
    #[serde(default)]
    pub dock_shortcut: String,
    #[serde(default)]
    pub dock_mouse_button: crate::shortcuts::MouseTrigger,
    #[serde(default = "default_auto_hide_delay_ms")]
    pub auto_hide_delay_ms: u32,
    #[serde(default = "default_true")]
    pub always_on_top: bool,
    #[serde(default)]
    pub hide_windows_taskbar: bool,
    #[serde(default = "default_true")]
    pub show_reflections: bool,
    #[serde(default = "default_true")]
    pub show_running_apps: bool,
    #[serde(default = "default_true")]
    pub merge_pinned_running: bool,
    #[serde(default)]
    pub window_grouping: WindowGroupingMode,
    #[serde(default = "default_true")]
    pub show_running_badge: bool,
    #[serde(default = "default_true")]
    pub show_clock_docklet: bool,
    #[serde(default = "default_true")]
    pub show_ai_docklet: bool,
    #[serde(default)]
    pub ai_docklet_style: AiDockletStyle,
    #[serde(default = "default_true")]
    pub show_ram_docklet: bool,
    #[serde(default = "default_true")]
    pub show_cpu_docklet: bool,
    #[serde(default = "default_true")]
    pub show_gpu_docklet: bool,
    #[serde(default = "default_true")]
    pub show_disk_docklet: bool,
    #[serde(default = "default_selected_disks")]
    pub selected_disks: Vec<String>,
    #[serde(default = "default_true")]
    pub show_power_plan_docklet: bool,
    #[serde(default = "default_true")]
    pub show_weather_docklet: bool,
    #[serde(default = "default_true")]
    pub show_dev_ports_docklet: bool,
    #[serde(default = "default_true")]
    pub show_system_tray_bar: bool,
    #[serde(default)]
    pub weather_location: String,
    #[serde(default = "default_weather_unit")]
    pub weather_unit: String,
    #[serde(default)]
    pub meteum_api_key: String,
    #[serde(default = "default_opacity")]
    pub opacity: f32,
    #[serde(default = "default_edge_offset")]
    pub edge_offset_px: u32,
    #[serde(default)]
    pub ai_panel_pinned: bool,
}

fn default_icon_size() -> u32 {
    50
}

fn default_magnification() -> f32 {
    1.62
}

fn default_magnification_radius() -> f32 {
    165.0
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> f32 {
    0.80
}

fn default_edge_offset() -> u32 {
    12
}

fn default_auto_hide_delay_ms() -> u32 {
    1200
}

fn default_selected_disks() -> Vec<String> {
    vec!["C:".to_string()]
}

fn default_cyber_neon_color() -> String {
    "#22d3ee".to_string()
}

fn default_icon_theme() -> String {
    "original".to_string()
}

fn default_weather_unit() -> String {
    "C".to_string()
}

impl Default for DockSettings {
    fn default() -> Self {
        Self {
            position: DockPosition::Bottom,
            theme: DockTheme::ObsidianGlass,
            icon_theme: default_icon_theme(),
            docklet_theme: DockletTheme::default(),
            cyber_neon_color: default_cyber_neon_color(),
            icon_size: default_icon_size(),
            magnification: default_magnification(),
            magnification_radius: default_magnification_radius(),
            auto_hide: false,
            dock_shortcut: String::new(),
            dock_mouse_button: crate::shortcuts::MouseTrigger::Off,
            auto_hide_delay_ms: default_auto_hide_delay_ms(),
            always_on_top: true,
            hide_windows_taskbar: false,
            show_reflections: true,
            show_running_apps: true,
            merge_pinned_running: true,
            window_grouping: WindowGroupingMode::Stacked,
            show_running_badge: true,
            show_clock_docklet: true,
            show_ai_docklet: true,
            ai_docklet_style: AiDockletStyle::CompactStack,
            show_ram_docklet: true,
            show_cpu_docklet: true,
            show_gpu_docklet: true,
            show_disk_docklet: true,
            selected_disks: default_selected_disks(),
            show_power_plan_docklet: true,
            show_weather_docklet: true,
            show_dev_ports_docklet: true,
            show_system_tray_bar: true,
            weather_location: String::new(),
            weather_unit: default_weather_unit(),
            meteum_api_key: String::new(),
            opacity: default_opacity(),
            edge_offset_px: default_edge_offset(),
            ai_panel_pinned: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWindow {
    pub label: String,
    pub used: f64,
    pub limit: f64,
    pub unit: String,
    pub cycle_hours: f64,
    pub next_reset_at: String,
    #[serde(default = "default_true")]
    pub auto_reset: bool,
    #[serde(default)]
    pub last_reset_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSubscription {
    pub id: String,
    pub provider: String,
    pub name: String,
    pub plan_name: String,
    pub accent_color: String,
    pub primary_window: UsageWindow,
    #[serde(default)]
    pub secondary_window: Option<UsageWindow>,
    #[serde(default = "default_true")]
    pub auto_track_local: bool,
    #[serde(default = "default_alert_threshold")]
    pub alert_threshold_pct: f64,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub launch_target: Option<String>,
}

fn default_alert_threshold() -> f64 {
    80.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default)]
    pub settings: DockSettings,
    #[serde(default = "default_dock_items")]
    pub items: Vec<DockItem>,
    #[serde(default = "default_subscriptions")]
    pub subscriptions: Vec<AiSubscription>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            settings: DockSettings::default(),
            items: default_dock_items(),
            subscriptions: default_subscriptions(),
        }
    }
}

pub fn default_dock_items() -> Vec<DockItem> {
    let mut items = vec![
        DockItem {
            id: "explorer".to_string(),
            name: "Explorador".to_string(),
            target: r"C:\Windows\explorer.exe".to_string(),
            args: None,
            icon: None,
            kind: DockItemKind::App,
        },
        DockItem {
            id: "terminal".to_string(),
            name: "Terminal".to_string(),
            target: "powershell.exe".to_string(),
            args: None,
            icon: Some("svg:terminal".to_string()),
            kind: DockItemKind::App,
        },
        DockItem {
            id: "browser".to_string(),
            name: "Navegador".to_string(),
            target: "https://www.google.com".to_string(),
            args: None,
            icon: Some("svg:browser".to_string()),
            kind: DockItemKind::Url,
        },
        DockItem {
            id: "sep-1".to_string(),
            name: "Separador".to_string(),
            target: String::new(),
            args: None,
            icon: None,
            kind: DockItemKind::Separator,
        },
    ];

    // Accesos directos a Codex, Claude Code y Gemini
    let codex_target = dirs::data_local_dir()
        .map(|d| {
            d.join("Programs")
                .join("OpenAI")
                .join("Codex")
                .join("Codex.exe")
        })
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "powershell.exe".to_string());
    let codex_args = if codex_target.ends_with("powershell.exe") {
        Some("-NoExit -Command codex".to_string())
    } else {
        None
    };

    items.push(DockItem {
        id: "app-codex".to_string(),
        name: "Codex".to_string(),
        target: codex_target,
        args: codex_args,
        icon: Some("svg:codex".to_string()),
        kind: DockItemKind::App,
    });

    items.push(DockItem {
        id: "app-claude-code".to_string(),
        name: "Claude Code".to_string(),
        target: "powershell.exe".to_string(),
        args: Some("-NoExit -Command claude".to_string()),
        icon: Some("svg:claude".to_string()),
        kind: DockItemKind::App,
    });

    items.push(DockItem {
        id: "app-gemini".to_string(),
        name: "Gemini".to_string(),
        target: "powershell.exe".to_string(),
        args: Some("-NoExit -Command gemini".to_string()),
        icon: Some("svg:gemini".to_string()),
        kind: DockItemKind::App,
    });

    items.push(DockItem {
        id: "sep-2".to_string(),
        name: "Separador".to_string(),
        target: String::new(),
        args: None,
        icon: None,
        kind: DockItemKind::Separator,
    });

    items.push(DockItem {
        id: "notepad".to_string(),
        name: "Bloc de Notas".to_string(),
        target: r"C:\Windows\System32\notepad.exe".to_string(),
        args: None,
        icon: None,
        kind: DockItemKind::App,
    });

    items
}

pub fn default_subscriptions() -> Vec<AiSubscription> {
    let now = Utc::now();
    let in_5h = (now + Duration::hours(5)).to_rfc3339();
    let in_24h = (now + Duration::hours(24)).to_rfc3339();
    let in_7d = (now + Duration::days(7)).to_rfc3339();
    let in_30d = (now + Duration::days(30)).to_rfc3339();

    vec![
        AiSubscription {
            id: "codex".to_string(),
            provider: "codex".to_string(),
            name: "OpenAI Codex".to_string(),
            plan_name: "ChatGPT Plus / Pro".to_string(),
            accent_color: "#10d7a0".to_string(),
            primary_window: UsageWindow {
                label: "Ventana 5 horas".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 5.0,
                next_reset_at: in_5h.clone(),
                auto_reset: true,
                last_reset_at: None,
            },
            secondary_window: Some(UsageWindow {
                label: "Límite Semanal".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 168.0,
                next_reset_at: in_7d.clone(),
                auto_reset: true,
                last_reset_at: None,
            }),
            auto_track_local: true,
            alert_threshold_pct: 80.0,
            notes: "Sincroniza actividad local en ~/.codex y calibra tu % exacto desde /status."
                .to_string(),
            launch_target: Some("powershell.exe".to_string()),
        },
        AiSubscription {
            id: "claude-code".to_string(),
            provider: "claude-code".to_string(),
            name: "Claude Code".to_string(),
            plan_name: "Claude Pro / Max".to_string(),
            accent_color: "#f59e48".to_string(),
            primary_window: UsageWindow {
                label: "Sesión 5 horas".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 5.0,
                next_reset_at: in_5h,
                auto_reset: true,
                last_reset_at: None,
            },
            secondary_window: Some(UsageWindow {
                label: "Cuota Semanal".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 168.0,
                next_reset_at: in_7d,
                auto_reset: true,
                last_reset_at: None,
            }),
            auto_track_local: true,
            alert_threshold_pct: 80.0,
            notes: "Lee estadísticas locales en ~/.claude y controla la ventana de 5h y semanal."
                .to_string(),
            launch_target: Some("powershell.exe".to_string()),
        },
        AiSubscription {
            id: "gemini".to_string(),
            provider: "gemini".to_string(),
            name: "Google Gemini".to_string(),
            plan_name: "Google AI Pro / Ultra".to_string(),
            accent_color: "#60a5fa".to_string(),
            primary_window: UsageWindow {
                label: "Cuota Diaria (24h)".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 24.0,
                next_reset_at: in_24h,
                auto_reset: true,
                last_reset_at: None,
            },
            secondary_window: Some(UsageWindow {
                label: "Ciclo Mensual".to_string(),
                used: 0.0,
                limit: 100.0,
                unit: "%".to_string(),
                cycle_hours: 720.0,
                next_reset_at: in_30d,
                auto_reset: true,
                last_reset_at: None,
            }),
            auto_track_local: true,
            alert_threshold_pct: 80.0,
            notes: "Monitorea sesiones en ~/.gemini y cuenta regresiva de restablecimiento diario."
                .to_string(),
            launch_target: Some("powershell.exe".to_string()),
        },
    ]
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("GrowthDock")
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn load_config() -> Result<AppConfig, String> {
    load_from_path(&config_file_path(), |backup| {
        crate::logger::warn(
            "config",
            format!("Configuración inválida guardada en {}", backup.display()),
        );
    })
}

fn load_from_path(path: &Path, on_backup: impl FnOnce(&Path)) -> Result<AppConfig, String> {
    let mut cfg = match fs::read(path) {
        Ok(bytes) => match serde_json::from_slice::<AppConfig>(&bytes) {
            Ok(cfg) => cfg,
            Err(_) => {
                // Conservar incluso archivos con UTF-8 inválido antes de regenerar la configuración.
                let backup = path.with_file_name(format!("config.json.{}.bak", new_id()));
                fs::rename(path, &backup)
                    .map_err(|e| format!("No se pudo respaldar {}: {e}", path.display()))?;
                on_backup(&backup);
                let defaults = AppConfig::default();
                save_to_path(path, &defaults)?;
                return Ok(defaults);
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let defaults = AppConfig::default();
            save_to_path(path, &defaults)?;
            return Ok(defaults);
        }
        Err(e) => return Err(format!("No se pudo leer {}: {e}", path.display())),
    };

    // Migrar accesos antiguos solo cuando se pueda resolver el ejecutable.
    let mut migrated = false;
    for item in &mut cfg.items {
        if item.kind == DockItemKind::App
            && item.args.is_none()
            && item.target.to_ascii_lowercase().ends_with(".lnk")
        {
            if let Some((real_exe, real_args)) =
                crate::installed_apps::resolve_lnk_to_direct_exe(Path::new(&item.target))
            {
                item.target = real_exe;
                item.args = real_args;
                migrated = true;
            }
        }
    }
    if migrated {
        save_to_path(path, &cfg)?;
    }
    Ok(cfg)
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    save_to_path(&config_file_path(), cfg)
}

fn save_to_path(path: &Path, cfg: &AppConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Error serializando configuración: {e}"))?;
    write_atomic(path, &json)
}

/// Escribe junto al destino para que un fallo de reemplazo nunca lo trunque.
pub fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
    }
    let tmp = path.with_file_name(format!(".growthdock-{}.tmp", new_id()));
    let result = fs::write(&tmp, contents).and_then(|()| {
        for _ in 0..5 {
            match fs::rename(&tmp, path) {
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                other => return other,
            }
        }
        fs::rename(&tmp, path)
    });
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(format!("No se pudo guardar {}: {e}", path.display()));
    }
    Ok(())
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trip_preserves_settings_and_empty_lists() {
        let dir = std::env::temp_dir().join(new_id());
        let path = dir.join("config.json");
        let mut cfg = load_from_path(&path, |_| panic!("Archivo nuevo")).unwrap();
        cfg.settings.icon_size = 61;
        cfg.settings.docklet_theme = DockletTheme::Original;
        cfg.settings.dock_shortcut = "Ctrl+Alt+D".into();
        cfg.settings.dock_mouse_button = crate::shortcuts::MouseTrigger::Forward;
        cfg.items.clear();
        cfg.subscriptions.clear();
        save_to_path(&path, &cfg).unwrap();
        let saved = load_from_path(&path, |_| panic!("Archivo válido")).unwrap();
        assert_eq!(saved.settings.icon_size, 61);
        assert_eq!(saved.settings.docklet_theme, DockletTheme::Original);
        assert_eq!(saved.settings.dock_shortcut, "Ctrl+Alt+D");
        assert_eq!(
            saved.settings.dock_mouse_button,
            crate::shortcuts::MouseTrigger::Forward
        );
        assert!(saved.items.is_empty());
        assert!(saved.subscriptions.is_empty());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn previous_settings_follow_the_icon_theme_by_default() {
        let mut old = serde_json::to_value(DockSettings::default()).unwrap();
        assert_eq!(old["dockletTheme"], "follow-icons");
        for field in ["dockletTheme", "dockShortcut", "dockMouseButton"] {
            old.as_object_mut().unwrap().remove(field);
        }
        old["iconTheme"] = "minimal-dark".into();
        let loaded: DockSettings = serde_json::from_value(old).unwrap();
        assert_eq!(loaded.docklet_theme, DockletTheme::FollowIcons);
        assert_eq!(loaded.icon_theme, "minimal-dark");
        assert!(loaded.dock_shortcut.is_empty());
        assert_eq!(
            loaded.dock_mouse_button,
            crate::shortcuts::MouseTrigger::Off
        );
    }

    #[test]
    fn damaged_configs_are_backed_up_byte_for_byte() {
        let dir = std::env::temp_dir().join(new_id());
        fs::create_dir(&dir).unwrap();
        let path = dir.join("config.json");
        let mut copies = Vec::new();
        for bytes in [b"{bad".as_slice(), &[0xff, 0xfe]] {
            fs::write(&path, bytes).unwrap();
            load_from_path(&path, |p| copies.push(p.to_owned())).unwrap();
            assert_eq!(fs::read(copies.last().unwrap()).unwrap(), bytes);
            serde_json::from_slice::<AppConfig>(&fs::read(&path).unwrap()).unwrap();
        }
        assert_ne!(copies[0], copies[1]);
        for backup in copies {
            fs::remove_file(backup).unwrap();
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn unreadable_path_does_not_trigger_reset_or_overwrite() {
        let dir = std::env::temp_dir().join(new_id());
        fs::create_dir(&dir).unwrap();
        assert!(load_from_path(&dir, |_| panic!("Error de lectura")).is_err());
        assert!(dir.is_dir());
        fs::remove_dir(dir).unwrap();
    }
}
