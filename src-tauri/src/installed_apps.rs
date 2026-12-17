use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub name: String,
    pub target: String,
    #[serde(default)]
    pub args: Option<String>,
    pub source: String,
    pub category: String,
}

const IGNORED_KEYWORDS: &[&str] = &[
    "uninstall",
    "desinstalar",
    "unins000",
    "uninst",
    "readme",
    "leeme",
    "léeme",
    "manual",
    "documentation",
    "documentación",
    "release notes",
    "changelog",
    "license",
    "licencia",
    "website",
    "web site",
    "visit ",
    "help",
    "ayuda",
    "redistributable",
    "repair",
    "updater",
    "crashpad",
    "crashhandler",
    "squirrel",
    "elevat",
    "vcredist",
];

fn is_noise_name(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    if lower.is_empty() || lower.len() < 2 {
        return true;
    }
    IGNORED_KEYWORDS.iter().any(|kw| lower.contains(kw))
}

fn infer_category(name: &str, folder_hint: &str) -> String {
    let hay = format!("{} {}", name, folder_hint).to_ascii_lowercase();
    if hay.contains("codex")
        || hay.contains("claude")
        || hay.contains("gemini")
        || hay.contains("chatgpt")
        || hay.contains("lm studio")
        || hay.contains("ollama")
        || hay.contains("copilot")
        || hay.contains("antigravity")
    {
        return "ia".to_string();
    }
    if hay.contains("code")
        || hay.contains("cursor")
        || hay.contains("windsurf")
        || hay.contains("git")
        || hay.contains("docker")
        || hay.contains("terminal")
        || hay.contains("powershell")
        || hay.contains("python")
        || hay.contains("node")
        || hay.contains("studio")
        || hay.contains("warp")
        || hay.contains("postman")
        || hay.contains("intellij")
        || hay.contains("pycharm")
        || hay.contains("rust")
    {
        return "dev".to_string();
    }
    if hay.contains("chrome")
        || hay.contains("edge")
        || hay.contains("firefox")
        || hay.contains("brave")
        || hay.contains("opera")
        || hay.contains("discord")
        || hay.contains("whatsapp")
        || hay.contains("telegram")
        || hay.contains("slack")
        || hay.contains("teams")
        || hay.contains("zoom")
        || hay.contains("outlook")
    {
        return "web".to_string();
    }
    if hay.contains("spotify")
        || hay.contains("vlc")
        || hay.contains("obs")
        || hay.contains("steam")
        || hay.contains("epic")
        || hay.contains("photoshop")
        || hay.contains("figma")
        || hay.contains("blender")
        || hay.contains("paint")
        || hay.contains("notion")
        || hay.contains("obsidian")
        || hay.contains("music")
        || hay.contains("video")
    {
        return "media".to_string();
    }
    "sistema".to_string()
}

fn resolve_squirrel_exe_if_applicable(target_exe: &Path, args: Option<&str>) -> Option<PathBuf> {
    let fname = target_exe
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if fname != "update.exe" {
        return None;
    }
    let args_str = args?;
    let tokens: Vec<&str> = args_str.split_whitespace().collect();
    let idx = tokens
        .iter()
        .position(|t| t.eq_ignore_ascii_case("--processstart"))?;
    let exe_wanted = tokens.get(idx + 1)?.trim_matches('"').trim_matches('\'');
    let parent = target_exe.parent()?;
    let mut app_dirs: Vec<PathBuf> = fs::read_dir(parent)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.to_ascii_lowercase().starts_with("app-"))
                    .unwrap_or(false)
        })
        .collect();
    app_dirs.sort();
    app_dirs.reverse();
    for dir in app_dirs {
        let candidate = dir.join(exe_wanted);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn scan_lnk_dir(
    dir: &Path,
    depth: usize,
    source: &str,
    folder_hint: &str,
    map: &mut HashMap<String, InstalledApp>,
) {
    if depth == 0 || !dir.exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };

        if meta.is_dir() {
            let sub_hint = entry.file_name().to_string_lossy().to_string();
            let lower_dir = sub_hint.to_ascii_lowercase();
            if lower_dir == "startup"
                || lower_dir == "inicio"
                || lower_dir == "administrative tools"
            {
                continue;
            }
            scan_lnk_dir(&path, depth - 1, source, &sub_hint, map);
        } else if meta.is_file() {
            let is_lnk = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("lnk"))
                .unwrap_or(false);
            if !is_lnk {
                continue;
            }

            let Some(stem) = path
                .file_stem()
                .map(|s| s.to_string_lossy().trim().to_string())
            else {
                continue;
            };
            if is_noise_name(&stem) {
                continue;
            }

            // Resolver el .lnk a su .exe original para añadir el ejecutable directo (sin flecha de acceso directo)
            let mut final_target = path.to_string_lossy().to_string();
            let mut final_args: Option<String> = None;
            let mut final_source = source.to_string();

            if let Some(lnk) = crate::icons::resolve_lnk(&path) {
                if let Some(t_str) = lnk.target_path {
                    let t_path = PathBuf::from(&t_str);
                    let is_exe = t_path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("exe"))
                        .unwrap_or(false);
                    if is_exe && t_path.is_file() {
                        if let Some(real_squirrel) =
                            resolve_squirrel_exe_if_applicable(&t_path, lnk.args.as_deref())
                        {
                            final_target = real_squirrel.to_string_lossy().to_string();
                            final_args = None;
                            final_source = format!("{source} · .exe");
                        } else {
                            let exe_stem =
                                t_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                            if !is_noise_name(exe_stem) {
                                final_target = t_str;
                                final_args = lnk.args;
                                final_source = format!("{source} · .exe");
                            }
                        }
                    }
                }
            }

            let key = stem.to_ascii_lowercase();
            map.entry(key).or_insert_with(|| InstalledApp {
                category: infer_category(&stem, folder_hint),
                name: stem,
                target: final_target,
                args: final_args,
                source: final_source,
            });
        }
    }
}

fn scan_local_programs(dir: &Path, map: &mut HashMap<String, InstalledApp>) {
    if !dir.exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let app_dir = entry.path();
        if !app_dir.is_dir() {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().to_string();
        if is_noise_name(&folder_name) {
            continue;
        }

        // Buscar un ejecutable principal en el primer o segundo nivel (ej. Programs\Cursor\Cursor.exe o Programs\OpenAI\Codex\Codex.exe)
        collect_top_exes(&app_dir, 2, &folder_name, map);
    }
}

fn collect_top_exes(
    dir: &Path,
    depth: usize,
    folder_hint: &str,
    map: &mut HashMap<String, InstalledApp>,
) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };

        if meta.is_dir() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            // Evitar carpetas internas de recursos/binarios auxiliares
            if matches!(
                name.as_str(),
                "resources" | "locales" | "bin" | "lib" | "libs" | "node_modules" | "swiftshader"
            ) {
                continue;
            }
            collect_top_exes(&path, depth - 1, &entry.file_name().to_string_lossy(), map);
        } else if meta.is_file() {
            let is_exe = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("exe"))
                .unwrap_or(false);
            if !is_exe {
                continue;
            }
            let Some(stem) = path
                .file_stem()
                .map(|s| s.to_string_lossy().trim().to_string())
            else {
                continue;
            };
            if is_noise_name(&stem) {
                continue;
            }
            let key = stem.to_ascii_lowercase();
            map.entry(key).or_insert_with(|| InstalledApp {
                category: infer_category(&stem, folder_hint),
                name: stem,
                target: path.to_string_lossy().to_string(),
                args: None,
                source: "Local · .exe".to_string(),
            });
        }
    }
}

fn add_builtin_windows_apps(map: &mut HashMap<String, InstalledApp>) {
    let candidates: &[(&str, &str, &str)] = &[
        (
            "Explorador de archivos",
            r"C:\Windows\explorer.exe",
            "sistema",
        ),
        ("Bloc de notas", r"C:\Windows\System32\notepad.exe", "media"),
        ("Calculadora", r"C:\Windows\System32\calc.exe", "media"),
        ("Paint", r"C:\Windows\System32\mspaint.exe", "media"),
        (
            "Administrador de tareas",
            r"C:\Windows\System32\Taskmgr.exe",
            "sistema",
        ),
        (
            "Símbolo del sistema (CMD)",
            r"C:\Windows\System32\cmd.exe",
            "dev",
        ),
        (
            "Windows PowerShell",
            r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
            "dev",
        ),
        ("Configuración de Windows", "ms-settings:", "sistema"),
    ];

    for (name, target, category) in candidates {
        let exists = target.starts_with("ms-") || Path::new(target).exists();
        if !exists {
            continue;
        }
        let key = name.to_ascii_lowercase();
        map.entry(key).or_insert_with(|| InstalledApp {
            name: (*name).to_string(),
            target: (*target).to_string(),
            args: None,
            source: "Windows".to_string(),
            category: (*category).to_string(),
        });
    }
}

/// Resuelve un archivo `.lnk` a su `.exe` original (incluyendo Squirrel `Update.exe --processStart`).
pub fn resolve_lnk_to_direct_exe(path: &Path) -> Option<(String, Option<String>)> {
    let is_lnk = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("lnk"))
        .unwrap_or(false);
    if !is_lnk || !path.is_file() {
        return None;
    }
    let lnk = crate::icons::resolve_lnk(path)?;
    let t_str = lnk.target_path?;
    let t_path = PathBuf::from(&t_str);
    let is_exe = t_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("exe"))
        .unwrap_or(false);
    if !is_exe || !t_path.is_file() {
        return None;
    }
    if let Some(real_squirrel) = resolve_squirrel_exe_if_applicable(&t_path, lnk.args.as_deref()) {
        return Some((real_squirrel.to_string_lossy().to_string(), None));
    }
    let exe_stem = t_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if is_noise_name(exe_stem) {
        return None;
    }
    Some((t_str, lnk.args))
}

/// Escanea el Menú Inicio de Windows (Usuario y Global), `%LOCALAPPDATA%\Programs`
/// y utilidades integradas del sistema para listar apps instaladas listas para fijar.
pub fn scan_installed_apps() -> Vec<InstalledApp> {
    let mut map: HashMap<String, InstalledApp> = HashMap::new();

    // 1. Menú Inicio del usuario actual (%APPDATA%\Microsoft\Windows\Start Menu\Programs)
    if let Some(roaming) = dirs::config_dir() {
        let user_start = roaming
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        scan_lnk_dir(&user_start, 3, "Usuario", "", &mut map);
    }

    // 2. Menú Inicio global (%ProgramData%\Microsoft\Windows\Start Menu\Programs)
    let program_data = std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let global_start = program_data
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");
    scan_lnk_dir(&global_start, 3, "Menú Inicio", "", &mut map);

    // 3. Aplicaciones locales (%LOCALAPPDATA%\Programs)
    if let Some(local) = dirs::data_local_dir() {
        scan_local_programs(&local.join("Programs"), &mut map);
    }

    // 4. Utilidades nativas de Windows
    add_builtin_windows_apps(&mut map);

    let mut list: Vec<InstalledApp> = map.into_values().collect();
    list.sort_by_key(|a| a.name.to_ascii_lowercase());
    list
}
