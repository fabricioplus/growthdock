use crate::config::{self, DockItem};
use crate::installed_apps::{self, InstalledApp};
use crate::logger;
use crate::windows_tracker::{self, RunningWindow};
use base64::Engine;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalIconEntry {
    pub key: String,
    pub dash_slug: Option<String>,
    pub source: String,
    pub color_file: Option<String>,
    pub mono_file: Option<String>,
    #[serde(default)]
    pub mono_is_white: bool,
    #[serde(default)]
    pub matched_apps: Vec<String>,
}

const ICON_PACK_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPackManifest {
    #[serde(default)]
    pub schema_version: u32,
    pub updated_at: Option<String>,
    pub detected_programs: usize,
    pub entries: HashMap<String, LocalIconEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalCachedIcon {
    pub key: String,
    pub dash_slug: Option<String>,
    pub source: String,
    pub color_data_url: Option<String>,
    pub mono_data_url: Option<String>,
    pub mono_is_white: bool,
    pub matched_apps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalIconPackBundle {
    pub updated_at: Option<String>,
    pub detected_programs: usize,
    pub synced_count: usize,
    pub disk_kb: u64,
    pub pack_dir: String,
    pub needs_upgrade: bool,
    pub icons: HashMap<String, LocalCachedIcon>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconPackSyncReport {
    pub downloaded_new: usize,
    pub skipped_cached: usize,
    pub failed: usize,
    pub detected_programs: usize,
    pub matched_programs: usize,
    pub total_cached: usize,
    pub disk_kb: u64,
    pub updated_at: String,
    pub bundle: LocalIconPackBundle,
}

#[derive(Debug, Clone)]
struct IconRule {
    key: &'static str,
    patterns: &'static [&'static str],
    dash_slug: Option<&'static str>,
    lobe_slug: Option<&'static str>,
    simple_slug: Option<&'static str>,
}

/// Reglas de alta precisión para programas de Windows, navegadores, IDEs, IA y utilidades comunes.
/// Cada slug `dash_slug` fue verificado en homarr-labs/dashboard-icons (dashboardicons.com).
const CURATED_RULES: &[IconRule] = &[
    // IA & Agentes
    IconRule {
        key: "claude-ai",
        patterns: &["claude", "anthropic"],
        dash_slug: Some("claude-ai"),
        lobe_slug: Some("claude-color"),
        simple_slug: Some("anthropic"),
    },
    IconRule {
        key: "openai",
        patterns: &["chatgpt", "openai", "codex"],
        dash_slug: Some("openai"),
        lobe_slug: Some("openai"),
        simple_slug: Some("openai"),
    },
    IconRule {
        key: "google-gemini",
        patterns: &["gemini", "aistudio"],
        dash_slug: Some("google-gemini"),
        lobe_slug: Some("gemini-color"),
        simple_slug: Some("googlegemini"),
    },
    IconRule {
        key: "antigravity",
        patterns: &["antigravity", "agy"],
        dash_slug: None,
        lobe_slug: Some("antigravity-color"),
        simple_slug: None,
    },
    IconRule {
        key: "cursor",
        patterns: &["cursor"],
        dash_slug: None,
        lobe_slug: Some("cursor"),
        simple_slug: Some("cursor"),
    },
    IconRule {
        key: "windsurf",
        patterns: &["windsurf", "codeium"],
        dash_slug: None,
        lobe_slug: Some("windsurf"),
        simple_slug: Some("windsurf"),
    },
    IconRule {
        key: "github-copilot",
        patterns: &["copilot"],
        dash_slug: Some("github-copilot"),
        lobe_slug: Some("githubcopilot"),
        simple_slug: Some("githubcopilot"),
    },
    IconRule {
        key: "perplexity",
        patterns: &["perplexity"],
        dash_slug: Some("perplexity"),
        lobe_slug: Some("perplexity-color"),
        simple_slug: Some("perplexity"),
    },
    IconRule {
        key: "deepseek",
        patterns: &["deepseek"],
        dash_slug: Some("deepseek"),
        lobe_slug: Some("deepseek-color"),
        simple_slug: Some("deepseek"),
    },
    IconRule {
        key: "ollama",
        patterns: &["ollama"],
        dash_slug: Some("ollama"),
        lobe_slug: Some("ollama"),
        simple_slug: Some("ollama"),
    },
    IconRule {
        key: "lmstudio",
        patterns: &["lm studio", "lmstudio"],
        dash_slug: None,
        lobe_slug: Some("lmstudio"),
        simple_slug: None,
    },
    IconRule {
        key: "grok",
        patterns: &["grok"],
        dash_slug: Some("grok"),
        lobe_slug: Some("grok"),
        simple_slug: Some("x"),
    },
    IconRule {
        key: "n8n",
        patterns: &["n8n"],
        dash_slug: Some("n8n"),
        lobe_slug: None,
        simple_slug: Some("n8n"),
    },
    // Navegadores
    IconRule {
        key: "brave",
        patterns: &["brave"],
        dash_slug: Some("brave"),
        lobe_slug: None,
        simple_slug: Some("brave"),
    },
    IconRule {
        key: "google-chrome",
        patterns: &["chrome", "chromium"],
        dash_slug: Some("google-chrome"),
        lobe_slug: None,
        simple_slug: Some("googlechrome"),
    },
    IconRule {
        key: "firefox",
        patterns: &["firefox", "zen browser", "waterfox", "librewolf"],
        dash_slug: Some("firefox"),
        lobe_slug: None,
        simple_slug: Some("firefoxbrowser"),
    },
    IconRule {
        key: "microsoft-edge",
        patterns: &["msedge", "microsoft edge", "edge"],
        dash_slug: Some("microsoft-edge"),
        lobe_slug: None,
        simple_slug: Some("microsoftedge"),
    },
    IconRule {
        key: "opera",
        patterns: &["opera"],
        dash_slug: Some("opera"),
        lobe_slug: None,
        simple_slug: Some("opera"),
    },
    IconRule {
        key: "vivaldi",
        patterns: &["vivaldi"],
        dash_slug: Some("vivaldi"),
        lobe_slug: None,
        simple_slug: Some("vivaldi"),
    },
    IconRule {
        key: "arc",
        patterns: &["arc browser", "arc.exe"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("arc"),
    },
    // Desarrollo & Terminales
    IconRule {
        key: "visual-studio-code",
        patterns: &["visual studio code", "vscode", "vs code", "code.exe"],
        dash_slug: Some("visual-studio-code"),
        lobe_slug: None,
        simple_slug: Some("visualstudiocode"),
    },
    IconRule {
        key: "terminal",
        patterns: &[
            "windows terminal",
            "wt.exe",
            "terminal",
            "cmd.exe",
            "conemu",
            "wezterm",
        ],
        dash_slug: Some("terminal"),
        lobe_slug: None,
        simple_slug: Some("windowsterminal"),
    },
    IconRule {
        key: "powershell",
        patterns: &["powershell", "pwsh"],
        dash_slug: Some("powershell"),
        lobe_slug: None,
        simple_slug: Some("powershell"),
    },
    IconRule {
        key: "alacritty",
        patterns: &["alacritty"],
        dash_slug: Some("alacritty"),
        lobe_slug: None,
        simple_slug: Some("alacritty"),
    },
    IconRule {
        key: "warp",
        patterns: &["warp"],
        dash_slug: Some("terminal"),
        lobe_slug: None,
        simple_slug: Some("warp"),
    },
    IconRule {
        key: "github",
        patterns: &["github"],
        dash_slug: Some("github"),
        lobe_slug: None,
        simple_slug: Some("github"),
    },
    IconRule {
        key: "git",
        patterns: &["git bash", "git gui", "gitkraken", "sourcetree"],
        dash_slug: Some("git"),
        lobe_slug: None,
        simple_slug: Some("git"),
    },
    IconRule {
        key: "docker",
        patterns: &["docker"],
        dash_slug: Some("docker"),
        lobe_slug: None,
        simple_slug: Some("docker"),
    },
    IconRule {
        key: "postman",
        patterns: &["postman"],
        dash_slug: Some("postman"),
        lobe_slug: None,
        simple_slug: Some("postman"),
    },
    IconRule {
        key: "intellij",
        patterns: &["intellij", "idea64"],
        dash_slug: Some("intellij"),
        lobe_slug: None,
        simple_slug: Some("intellijidea"),
    },
    IconRule {
        key: "jetbrains-toolbox",
        patterns: &[
            "jetbrains",
            "pycharm",
            "webstorm",
            "rider",
            "goland",
            "clion",
            "datagrip",
            "phpstorm",
            "android studio",
        ],
        dash_slug: Some("jetbrains-toolbox"),
        lobe_slug: None,
        simple_slug: Some("jetbrains"),
    },
    IconRule {
        key: "neovim",
        patterns: &["neovim", "nvim"],
        dash_slug: Some("neovim"),
        lobe_slug: None,
        simple_slug: Some("neovim"),
    },
    IconRule {
        key: "sublime-merge",
        patterns: &["sublime"],
        dash_slug: Some("sublime-merge"),
        lobe_slug: None,
        simple_slug: Some("sublimetext"),
    },
    IconRule {
        key: "python",
        patterns: &["python", "idle"],
        dash_slug: Some("python"),
        lobe_slug: None,
        simple_slug: Some("python"),
    },
    IconRule {
        key: "rust",
        patterns: &["rustup", "cargo"],
        dash_slug: Some("rust"),
        lobe_slug: None,
        simple_slug: Some("rust"),
    },
    IconRule {
        key: "nodejs",
        patterns: &["node.js", "nodejs"],
        dash_slug: Some("nodejs"),
        lobe_slug: None,
        simple_slug: Some("nodedotjs"),
    },
    IconRule {
        key: "pgadmin",
        patterns: &["pgadmin", "postgresql", "dbeaver"],
        dash_slug: Some("pgadmin"),
        lobe_slug: None,
        simple_slug: Some("postgresql"),
    },
    IconRule {
        key: "cloudflare",
        patterns: &["cloudflare"],
        dash_slug: Some("cloudflare"),
        lobe_slug: None,
        simple_slug: Some("cloudflare"),
    },
    IconRule {
        key: "vercel",
        patterns: &["vercel"],
        dash_slug: Some("vercel"),
        lobe_slug: None,
        simple_slug: Some("vercel"),
    },
    IconRule {
        key: "supabase",
        patterns: &["supabase"],
        dash_slug: Some("supabase"),
        lobe_slug: None,
        simple_slug: Some("supabase"),
    },
    IconRule {
        key: "linear",
        patterns: &["linear"],
        dash_slug: Some("linear"),
        lobe_slug: None,
        simple_slug: Some("linear"),
    },
    IconRule {
        key: "jira",
        patterns: &["jira"],
        dash_slug: Some("jira"),
        lobe_slug: None,
        simple_slug: Some("jira"),
    },
    // Comunicación & Web
    IconRule {
        key: "discord",
        patterns: &["discord"],
        dash_slug: Some("discord"),
        lobe_slug: None,
        simple_slug: Some("discord"),
    },
    IconRule {
        key: "whatsapp",
        patterns: &["whatsapp"],
        dash_slug: Some("whatsapp"),
        lobe_slug: None,
        simple_slug: Some("whatsapp"),
    },
    IconRule {
        key: "telegram",
        patterns: &["telegram"],
        dash_slug: Some("telegram"),
        lobe_slug: None,
        simple_slug: Some("telegram"),
    },
    IconRule {
        key: "slack",
        patterns: &["slack"],
        dash_slug: Some("slack"),
        lobe_slug: None,
        simple_slug: Some("slack"),
    },
    IconRule {
        key: "microsoft-teams",
        patterns: &["microsoft teams", "ms-teams", "teams"],
        dash_slug: Some("microsoft-teams"),
        lobe_slug: None,
        simple_slug: Some("microsoftteams"),
    },
    IconRule {
        key: "zoom",
        patterns: &["zoom"],
        dash_slug: Some("zoom"),
        lobe_slug: None,
        simple_slug: Some("zoom"),
    },
    IconRule {
        key: "signal",
        patterns: &["signal"],
        dash_slug: Some("signal"),
        lobe_slug: None,
        simple_slug: Some("signal"),
    },
    IconRule {
        key: "facebook-messenger",
        patterns: &["messenger"],
        dash_slug: Some("facebook-messenger"),
        lobe_slug: None,
        simple_slug: Some("messenger"),
    },
    IconRule {
        key: "gmail",
        patterns: &["gmail"],
        dash_slug: Some("gmail"),
        lobe_slug: None,
        simple_slug: Some("gmail"),
    },
    IconRule {
        key: "microsoft-outlook",
        patterns: &["outlook", "thunderbird"],
        dash_slug: Some("microsoft-outlook"),
        lobe_slug: None,
        simple_slug: Some("microsoftoutlook"),
    },
    IconRule {
        key: "google-drive",
        patterns: &["google drive", "gdrive"],
        dash_slug: Some("google-drive"),
        lobe_slug: None,
        simple_slug: Some("googledrive"),
    },
    IconRule {
        key: "google-calendar",
        patterns: &["google calendar"],
        dash_slug: Some("google-calendar"),
        lobe_slug: None,
        simple_slug: Some("googlecalendar"),
    },
    IconRule {
        key: "google-meet",
        patterns: &["google meet"],
        dash_slug: Some("google-meet"),
        lobe_slug: None,
        simple_slug: Some("googlemeet"),
    },
    IconRule {
        key: "reddit",
        patterns: &["reddit"],
        dash_slug: Some("reddit"),
        lobe_slug: None,
        simple_slug: Some("reddit"),
    },
    IconRule {
        key: "x",
        patterns: &["twitter", "x.com"],
        dash_slug: Some("x"),
        lobe_slug: None,
        simple_slug: Some("x"),
    },
    IconRule {
        key: "instagram",
        patterns: &["instagram"],
        dash_slug: Some("instagram"),
        lobe_slug: None,
        simple_slug: Some("instagram"),
    },
    IconRule {
        key: "facebook",
        patterns: &["facebook"],
        dash_slug: Some("facebook"),
        lobe_slug: None,
        simple_slug: Some("facebook"),
    },
    IconRule {
        key: "linkedin",
        patterns: &["linkedin"],
        dash_slug: Some("linkedin"),
        lobe_slug: None,
        simple_slug: Some("linkedin"),
    },
    // Media, Diseño, Gaming & Productividad
    IconRule {
        key: "youtube-music",
        patterns: &["youtube music"],
        dash_slug: Some("youtube-music"),
        lobe_slug: None,
        simple_slug: Some("youtubemusic"),
    },
    IconRule {
        key: "youtube",
        patterns: &["youtube"],
        dash_slug: Some("youtube"),
        lobe_slug: None,
        simple_slug: Some("youtube"),
    },
    IconRule {
        key: "spotify",
        patterns: &["spotify"],
        dash_slug: Some("spotify"),
        lobe_slug: None,
        simple_slug: Some("spotify"),
    },
    IconRule {
        key: "twitch",
        patterns: &["twitch"],
        dash_slug: Some("twitch"),
        lobe_slug: None,
        simple_slug: Some("twitch"),
    },
    IconRule {
        key: "netflix",
        patterns: &["netflix"],
        dash_slug: Some("netflix"),
        lobe_slug: None,
        simple_slug: Some("netflix"),
    },
    IconRule {
        key: "prime-video",
        patterns: &["prime video"],
        dash_slug: Some("prime-video"),
        lobe_slug: None,
        simple_slug: Some("primevideo"),
    },
    IconRule {
        key: "notion",
        patterns: &["notion"],
        dash_slug: Some("notion"),
        lobe_slug: None,
        simple_slug: Some("notion"),
    },
    IconRule {
        key: "obsidian",
        patterns: &["obsidian"],
        dash_slug: Some("obsidian"),
        lobe_slug: None,
        simple_slug: Some("obsidian"),
    },
    IconRule {
        key: "figma",
        patterns: &["figma"],
        dash_slug: Some("figma"),
        lobe_slug: None,
        simple_slug: Some("figma"),
    },
    IconRule {
        key: "canva",
        patterns: &["canva"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("canva"),
    },
    IconRule {
        key: "blender",
        patterns: &["blender"],
        dash_slug: Some("blender"),
        lobe_slug: None,
        simple_slug: Some("blender"),
    },
    IconRule {
        key: "obs-studio",
        patterns: &["obs studio", "obs64", "obs32"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("obsstudio"),
    },
    IconRule {
        key: "vlc",
        patterns: &["vlc"],
        dash_slug: Some("video"),
        lobe_slug: None,
        simple_slug: Some("vlcmediaplayer"),
    },
    IconRule {
        key: "adobe",
        patterns: &[
            "photoshop",
            "premiere",
            "illustrator",
            "after effects",
            "lightroom",
            "acrobat",
            "adobe",
        ],
        dash_slug: Some("adobe"),
        lobe_slug: None,
        simple_slug: Some("adobe"),
    },
    IconRule {
        key: "microsoft-word",
        patterns: &["microsoft word", "winword", "word"],
        dash_slug: Some("microsoft-word"),
        lobe_slug: None,
        simple_slug: Some("microsoftword"),
    },
    IconRule {
        key: "microsoft-excel",
        patterns: &["microsoft excel", "excel"],
        dash_slug: Some("microsoft-excel"),
        lobe_slug: None,
        simple_slug: Some("microsoftexcel"),
    },
    IconRule {
        key: "microsoft-powerpoint",
        patterns: &["powerpoint", "powerpnt"],
        dash_slug: Some("microsoft-powerpoint"),
        lobe_slug: None,
        simple_slug: Some("microsoftpowerpoint"),
    },
    IconRule {
        key: "atlassian-trello",
        patterns: &["trello"],
        dash_slug: Some("atlassian-trello"),
        lobe_slug: None,
        simple_slug: Some("trello"),
    },
    IconRule {
        key: "miro",
        patterns: &["miro"],
        dash_slug: Some("miro"),
        lobe_slug: None,
        simple_slug: Some("miro"),
    },
    IconRule {
        key: "evernote",
        patterns: &["evernote"],
        dash_slug: Some("evernote"),
        lobe_slug: None,
        simple_slug: Some("evernote"),
    },
    // Juegos específicos SIEMPRE antes de sus launchers (Steam / Epic / Riot / Xbox)
    IconRule {
        key: "dota-2",
        patterns: &["dota 2", "dota2", "dota"],
        dash_slug: Some("dota-2-icon"),
        lobe_slug: None,
        simple_slug: Some("dota2"),
    },
    IconRule {
        key: "valorant",
        patterns: &["valorant"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("valorant"),
    },
    IconRule {
        key: "league-of-legends",
        patterns: &["league of legends"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("leagueoflegends"),
    },
    IconRule {
        key: "minecraft",
        patterns: &["minecraft"],
        dash_slug: Some("minecraft"),
        lobe_slug: None,
        simple_slug: None,
    },
    IconRule {
        key: "roblox",
        patterns: &["roblox"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("roblox"),
    },
    IconRule {
        key: "steam",
        patterns: &["steam"],
        dash_slug: Some("steam"),
        lobe_slug: None,
        simple_slug: Some("steam"),
    },
    IconRule {
        key: "epic-games",
        patterns: &["epic games", "epicgameslauncher"],
        dash_slug: Some("epic-games"),
        lobe_slug: None,
        simple_slug: Some("epicgames"),
    },
    IconRule {
        key: "riot-games",
        patterns: &["riot client", "riot games"],
        dash_slug: None,
        lobe_slug: None,
        simple_slug: Some("riotgames"),
    },
    IconRule {
        key: "xbox-game-pass",
        patterns: &["xbox", "battle.net", "ea app", "ubisoft"],
        dash_slug: Some("xbox-game-pass"),
        lobe_slug: None,
        simple_slug: Some("xbox"),
    },
    IconRule {
        key: "plex",
        patterns: &["plex"],
        dash_slug: Some("plex"),
        lobe_slug: None,
        simple_slug: Some("plex"),
    },
    IconRule {
        key: "jellyfin",
        patterns: &["jellyfin"],
        dash_slug: Some("jellyfin"),
        lobe_slug: None,
        simple_slug: Some("jellyfin"),
    },
    // Sistema & Utilidades
    IconRule {
        key: "windows-explorer",
        patterns: &["explorer.exe", "explorador", "file explorer"],
        dash_slug: Some("windows-explorer"),
        lobe_slug: None,
        simple_slug: Some("files"),
    },
    IconRule {
        key: "microsoft-onedrive",
        patterns: &["onedrive"],
        dash_slug: Some("microsoft-onedrive"),
        lobe_slug: None,
        simple_slug: Some("microsoftonedrive"),
    },
    IconRule {
        key: "dropbox",
        patterns: &["dropbox"],
        dash_slug: Some("dropbox"),
        lobe_slug: None,
        simple_slug: Some("dropbox"),
    },
    IconRule {
        key: "tailscale",
        patterns: &["tailscale"],
        dash_slug: Some("tailscale"),
        lobe_slug: None,
        simple_slug: Some("tailscale"),
    },
    IconRule {
        key: "bitwarden",
        patterns: &["bitwarden"],
        dash_slug: Some("bitwarden"),
        lobe_slug: None,
        simple_slug: Some("bitwarden"),
    },
    IconRule {
        key: "1password",
        patterns: &["1password"],
        dash_slug: Some("1password"),
        lobe_slug: None,
        simple_slug: Some("1password"),
    },
    IconRule {
        key: "keepassxc",
        patterns: &["keepass"],
        dash_slug: Some("keepassxc"),
        lobe_slug: None,
        simple_slug: Some("keepassxc"),
    },
    IconRule {
        key: "7zip",
        patterns: &["7-zip", "7zfm", "winrar"],
        dash_slug: Some("7zip"),
        lobe_slug: None,
        simple_slug: Some("7zip"),
    },
    IconRule {
        key: "anydesk",
        patterns: &["anydesk"],
        dash_slug: Some("anydesk"),
        lobe_slug: None,
        simple_slug: Some("anydesk"),
    },
    IconRule {
        key: "rustdesk",
        patterns: &["rustdesk"],
        dash_slug: Some("rustdesk"),
        lobe_slug: None,
        simple_slug: Some("rustdesk"),
    },
    IconRule {
        key: "nordvpn",
        patterns: &["nordvpn"],
        dash_slug: Some("nordvpn"),
        lobe_slug: None,
        simple_slug: Some("nordvpn"),
    },
    IconRule {
        key: "proton-vpn",
        patterns: &["proton vpn", "protonvpn"],
        dash_slug: Some("proton-vpn"),
        lobe_slug: None,
        simple_slug: Some("protonvpn"),
    },
    IconRule {
        key: "qbittorrent",
        patterns: &["qbittorrent", "utorrent", "bittorrent"],
        dash_slug: Some("qbittorrent"),
        lobe_slug: None,
        simple_slug: Some("qbittorrent"),
    },
    IconRule {
        key: "nvidia",
        patterns: &["nvidia", "geforce"],
        dash_slug: Some("nvidia"),
        lobe_slug: None,
        simple_slug: Some("nvidia"),
    },
    IconRule {
        key: "amd",
        patterns: &["amd software", "radeon"],
        dash_slug: Some("amd"),
        lobe_slug: None,
        simple_slug: Some("amd"),
    },
    IconRule {
        key: "logitech",
        patterns: &["logitech", "lghub"],
        dash_slug: Some("logitech"),
        lobe_slug: None,
        simple_slug: Some("logitech"),
    },
    IconRule {
        key: "windows-11",
        patterns: &[
            "taskmgr",
            "administrador de tareas",
            "configuración",
            "settings",
            "panel de control",
        ],
        dash_slug: Some("windows-11"),
        lobe_slug: None,
        simple_slug: Some("windows11"),
    },
];

pub fn icon_packs_dir() -> PathBuf {
    config::app_data_dir().join("icon_packs")
}

fn svg_cache_dir() -> PathBuf {
    icon_packs_dir().join("svg")
}

fn manifest_path() -> PathBuf {
    icon_packs_dir().join("manifest.json")
}

fn load_manifest() -> IconPackManifest {
    let path = manifest_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(parsed) = serde_json::from_str::<IconPackManifest>(&raw) {
            return parsed;
        }
    }
    IconPackManifest::default()
}

fn save_manifest(manifest: &IconPackManifest) -> Result<(), String> {
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("Error serializando manifest de iconos: {e}"))?;
    config::write_atomic(&manifest_path(), &json)
}

fn sanitize_filename(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

fn to_slug_candidate(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

fn extract_exe_stem(target: &str) -> String {
    Path::new(target)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn token_matches(haystack: &str, pat: &str) -> bool {
    if pat.contains(' ') || pat.contains('.') || pat.contains('-') {
        return haystack.contains(pat);
    }
    // Coincidencia por límite de palabra para evitar falsos positivos (ej. "edge" en "knowledge" o "word" en "password")
    let bytes = haystack.as_bytes();
    let pbytes = pat.as_bytes();
    if pbytes.is_empty() || pbytes.len() > bytes.len() {
        return false;
    }
    let mut idx = 0usize;
    while let Some(pos) = haystack[idx..].find(pat) {
        let abs = idx + pos;
        let left_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let end = abs + pbytes.len();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        idx = abs + 1;
    }
    false
}

fn extract_file_name(target: &str) -> String {
    Path::new(target)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn extract_meaningful_parent_dir(target: &str) -> String {
    let Some(parent) = Path::new(target).parent() else {
        return String::new();
    };
    let dir_name = parent
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if matches!(
        dir_name.as_str(),
        "" | "bin"
            | "win64"
            | "win32"
            | "x64"
            | "x86"
            | "app"
            | "apps"
            | "game"
            | "games"
            | "steam"
            | "programs"
            | "desktop"
            | "onedrive"
            | "dropbox"
            | "system32"
            | "syswow64"
            | "windows"
            | "program files"
            | "program files (x86)"
            | "local"
            | "roaming"
            | "appdata"
            | "users"
            | "common"
            | "start menu"
            | "microsoft"
            | "google"
    ) {
        return String::new();
    }
    dir_name
}

fn match_curated_rule(
    name: &str,
    target: &str,
    icon_token: Option<&str>,
) -> Option<&'static IconRule> {
    let stem = extract_exe_stem(target);
    let file_name = extract_file_name(target);
    let clean_icon = icon_token
        .unwrap_or("")
        .trim_start_matches("dash:")
        .trim_start_matches("lobe:")
        .trim_start_matches("brand:")
        .trim_start_matches("svg:")
        .trim_start_matches("hn:");

    // Casos exactos de ejecutables muy comunes
    if stem == "code" || stem == "code - insiders" {
        return CURATED_RULES.iter().find(|r| r.key == "visual-studio-code");
    }
    if stem == "wt" || stem == "windowsterminal" {
        return CURATED_RULES.iter().find(|r| r.key == "terminal");
    }
    if stem == "explorer" {
        return CURATED_RULES.iter().find(|r| r.key == "windows-explorer");
    }

    // Pasada 1 (alta precisión): SOLO nombre visible + nombre del ejecutable + token de icono
    // Evita que carpetas contenedoras como `\Steam\`, `\OneDrive\` o `\Dropbox\` secuestren juegos o apps (ej. Dota 2).
    let primary_haystack = format!(
        "{} {} {} {}",
        name.to_ascii_lowercase(),
        stem,
        file_name,
        clean_icon.to_ascii_lowercase()
    );
    for rule in CURATED_RULES {
        for pat in rule.patterns {
            if token_matches(&primary_haystack, pat) {
                return Some(rule);
            }
        }
    }

    // Pasada 2 (respaldo seguro): carpeta inmediata de la app solo si no es genérica
    let parent_dir = extract_meaningful_parent_dir(target);
    if !parent_dir.is_empty() {
        for rule in CURATED_RULES {
            for pat in rule.patterns {
                if token_matches(&parent_dir, pat) {
                    return Some(rule);
                }
            }
        }
    }
    None
}

fn is_valid_svg(body: &str) -> bool {
    let trimmed = body.trim_start();
    if trimmed.len() < 32 {
        return false;
    }
    let head: String = trimmed
        .chars()
        .take(512)
        .collect::<String>()
        .to_ascii_lowercase();
    let lower_tail = body
        .chars()
        .rev()
        .take(64)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>()
        .to_ascii_lowercase();
    (head.contains("<svg") || head.starts_with("<?xml"))
        && (lower_tail.contains("</svg>") || body.to_ascii_lowercase().contains("</svg>"))
}

fn is_valid_png(bytes: &[u8]) -> bool {
    bytes.len() > 64 && bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
}

fn file_bytes_to_data_url(filename: &str, bytes: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
    if filename.to_ascii_lowercase().ends_with(".png") {
        format!("data:image/png;base64,{b64}")
    } else {
        format!("data:image/svg+xml;base64,{b64}")
    }
}

fn compute_dir_size_kb(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut total: u64 = 0;
    for entry in entries.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total += meta.len();
            } else if meta.is_dir() {
                total += compute_dir_size_kb(&entry.path()) * 1024;
            }
        }
    }
    total.div_ceil(1024)
}

pub fn get_local_icon_pack_bundle() -> LocalIconPackBundle {
    let manifest = load_manifest();
    let svg_dir = svg_cache_dir();
    let mut icons: HashMap<String, LocalCachedIcon> = HashMap::new();

    for (key, entry) in &manifest.entries {
        let color_data_url = entry
            .color_file
            .as_ref()
            .and_then(|f| fs::read(svg_dir.join(f)).ok().map(|b| (f.as_str(), b)))
            .filter(|(_, b)| !b.is_empty())
            .map(|(f, b)| file_bytes_to_data_url(f, &b));

        let mono_data_url = entry
            .mono_file
            .as_ref()
            .and_then(|f| fs::read(svg_dir.join(f)).ok().map(|b| (f.as_str(), b)))
            .filter(|(_, b)| !b.is_empty())
            .map(|(f, b)| file_bytes_to_data_url(f, &b));

        if color_data_url.is_some() || mono_data_url.is_some() {
            icons.insert(
                key.clone(),
                LocalCachedIcon {
                    key: entry.key.clone(),
                    dash_slug: entry.dash_slug.clone(),
                    source: entry.source.clone(),
                    color_data_url,
                    mono_data_url,
                    mono_is_white: entry.mono_is_white,
                    matched_apps: entry.matched_apps.clone(),
                },
            );
        }
    }

    let disk_kb = compute_dir_size_kb(&icon_packs_dir());
    let needs_upgrade = manifest.schema_version < ICON_PACK_SCHEMA_VERSION;
    LocalIconPackBundle {
        updated_at: manifest.updated_at,
        detected_programs: manifest.detected_programs,
        synced_count: icons.len(),
        disk_kb,
        pack_dir: icon_packs_dir().to_string_lossy().to_string(),
        needs_upgrade,
        icons,
    }
}

// ==================== CLIENTE WINHTTP REUTILIZABLE (CERO CRATES, CERO CONSOLA) ====================
#[cfg(windows)]
mod http {
    use std::collections::HashMap;
    use std::ffi::c_void;

    type HInternet = *mut c_void;

    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> HInternet;
        fn WinHttpSetTimeouts(
            handle: HInternet,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
        fn WinHttpConnect(
            session: HInternet,
            server_name: *const u16,
            server_port: u16,
            reserved: u32,
        ) -> HInternet;
        fn WinHttpOpenRequest(
            connect: HInternet,
            verb: *const u16,
            object_name: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> HInternet;
        fn WinHttpSendRequest(
            request: HInternet,
            headers: *const u16,
            headers_length: u32,
            optional: *const c_void,
            optional_length: u32,
            total_length: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: HInternet, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: HInternet,
            info_level: u32,
            name: *const u16,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpQueryDataAvailable(request: HInternet, bytes_available: *mut u32) -> i32;
        fn WinHttpReadData(
            request: HInternet,
            buffer: *mut c_void,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: HInternet) -> i32;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub struct PooledClient {
        session: HInternet,
        conns: HashMap<String, HInternet>,
    }

    impl PooledClient {
        pub fn new() -> Result<Self, String> {
            let agent = to_wide_null("GrowthDock/0.1.0 (Windows; IconPackSync)");
            unsafe {
                let mut session = WinHttpOpen(
                    agent.as_ptr(),
                    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                    std::ptr::null(),
                    std::ptr::null(),
                    0,
                );
                if session.is_null() {
                    session = WinHttpOpen(
                        agent.as_ptr(),
                        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                        std::ptr::null(),
                        std::ptr::null(),
                        0,
                    );
                }
                if session.is_null() {
                    return Err("No se pudo inicializar WinHTTP".to_string());
                }
                WinHttpSetTimeouts(session, 4500, 4500, 5000, 9000);
                Ok(Self {
                    session,
                    conns: HashMap::new(),
                })
            }
        }

        fn conn_for(&mut self, host: &str) -> Result<HInternet, String> {
            if let Some(&h) = self.conns.get(host) {
                return Ok(h);
            }
            let host_w = to_wide_null(host);
            let conn = unsafe { WinHttpConnect(self.session, host_w.as_ptr(), 443, 0) };
            if conn.is_null() {
                return Err(format!("No se pudo conectar con {host}"));
            }
            self.conns.insert(host.to_string(), conn);
            Ok(conn)
        }

        pub fn get_bytes(
            &mut self,
            host: &str,
            path: &str,
            max_bytes: usize,
        ) -> Result<(u32, Vec<u8>), String> {
            let conn = self.conn_for(host)?;
            let verb_w = to_wide_null("GET");
            let path_w = to_wide_null(path);

            unsafe {
                let req = WinHttpOpenRequest(
                    conn,
                    verb_w.as_ptr(),
                    path_w.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    WINHTTP_FLAG_SECURE,
                );
                if req.is_null() {
                    return Err(format!("Error abriendo solicitud HTTPS {host}{path}"));
                }

                struct ReqGuard(HInternet);
                impl Drop for ReqGuard {
                    fn drop(&mut self) {
                        if !self.0.is_null() {
                            unsafe {
                                WinHttpCloseHandle(self.0);
                            }
                        }
                    }
                }
                let _guard = ReqGuard(req);

                if WinHttpSendRequest(req, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
                    return Err(format!("Error enviando solicitud a {host}"));
                }
                if WinHttpReceiveResponse(req, std::ptr::null_mut()) == 0 {
                    return Err(format!("Sin respuesta de {host}"));
                }

                let mut status: u32 = 0;
                let mut status_len = std::mem::size_of::<u32>() as u32;
                WinHttpQueryHeaders(
                    req,
                    WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                    std::ptr::null(),
                    &mut status as *mut u32 as *mut c_void,
                    &mut status_len,
                    std::ptr::null_mut(),
                );

                let mut bytes: Vec<u8> = Vec::with_capacity(4096);
                loop {
                    let mut avail: u32 = 0;
                    if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                        break;
                    }
                    let chunk = avail.min(32768) as usize;
                    let mut buf = vec![0u8; chunk];
                    let mut read: u32 = 0;
                    if WinHttpReadData(
                        req,
                        buf.as_mut_ptr() as *mut c_void,
                        chunk as u32,
                        &mut read,
                    ) == 0
                        || read == 0
                    {
                        break;
                    }
                    bytes.extend_from_slice(&buf[..read as usize]);
                    if bytes.len() >= max_bytes {
                        break;
                    }
                }

                Ok((status, bytes))
            }
        }

        pub fn get_text(
            &mut self,
            host: &str,
            path: &str,
            max_bytes: usize,
        ) -> Result<(u32, String), String> {
            let (status, bytes) = self.get_bytes(host, path, max_bytes)?;
            Ok((status, String::from_utf8_lossy(&bytes).to_string()))
        }
    }

    impl Drop for PooledClient {
        fn drop(&mut self) {
            unsafe {
                for (_, conn) in self.conns.drain() {
                    if !conn.is_null() {
                        WinHttpCloseHandle(conn);
                    }
                }
                if !self.session.is_null() {
                    WinHttpCloseHandle(self.session);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod http {
    pub struct PooledClient;
    impl PooledClient {
        pub fn new() -> Result<Self, String> {
            Err("Solo compatible en Windows".to_string())
        }
        pub fn get_bytes(
            &mut self,
            _h: &str,
            _p: &str,
            _m: usize,
        ) -> Result<(u32, Vec<u8>), String> {
            Err("Solo compatible en Windows".to_string())
        }
        pub fn get_text(&mut self, _h: &str, _p: &str, _m: usize) -> Result<(u32, String), String> {
            Err("Solo compatible en Windows".to_string())
        }
    }
}

#[derive(Debug, Clone)]
struct SelfhstMeta {
    has_svg: bool,
    has_png: bool,
    has_light: bool,
    has_dark: bool,
}

#[derive(Debug, Clone, Default)]
struct RemoteCatalogIndex {
    dash_svgs: HashSet<String>,
    dash_pngs: HashSet<String>,
    selfhst: HashMap<String, SelfhstMeta>,
}

#[derive(Debug, Clone)]
struct SyncTarget {
    key: String,
    dash_slug: Option<String>,
    dash_png_only: bool,
    selfhst_slug: Option<String>,
    lobe_slug: Option<String>,
    simple_slug: Option<String>,
    matched_apps: Vec<String>,
}

fn fetch_remote_catalog_index(client: &mut http::PooledClient) -> RemoteCatalogIndex {
    let mut index = RemoteCatalogIndex::default();

    // 1) homarr-labs/dashboard-icons (SVG + PNG)
    match client.get_text(
        "cdn.jsdelivr.net",
        "/gh/homarr-labs/dashboard-icons/tree.json",
        6 * 1024 * 1024,
    ) {
        Ok((200, body)) => {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) {
                if let Some(arr) = val.get("svg").and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            let slug = s.trim_end_matches(".svg").to_ascii_lowercase();
                            if !slug.is_empty() {
                                index.dash_svgs.insert(slug);
                            }
                        }
                    }
                }
                if let Some(arr) = val.get("png").and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            let slug = s.trim_end_matches(".png").to_ascii_lowercase();
                            if !slug.is_empty() {
                                index.dash_pngs.insert(slug);
                            }
                        }
                    }
                }
            }
        }
        Ok((code, _)) => {
            logger::warn(
                "icons",
                format!("dashboard-icons tree.json devolvió HTTP {code}"),
            );
        }
        Err(e) => {
            logger::warn(
                "icons",
                format!("No se pudo consultar dashboard-icons tree.json: {e}"),
            );
        }
    }

    // 2) selfh.st/icons (agregado por dashboardicons.com — 3,100+ iconos con SVG/PNG/Light/Dark)
    match client.get_text(
        "cdn.jsdelivr.net",
        "/gh/selfhst/icons/index.json",
        6 * 1024 * 1024,
    ) {
        Ok((200, body)) => {
            if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&body) {
                for item in arr {
                    let Some(reference) = item.get("Reference").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let slug = reference.trim().to_ascii_lowercase();
                    if slug.is_empty() {
                        continue;
                    }
                    let is_yes = |field: &str| {
                        item.get(field)
                            .and_then(|v| v.as_str())
                            .map(|s| s.eq_ignore_ascii_case("yes"))
                            .unwrap_or(false)
                    };
                    index.selfhst.insert(
                        slug,
                        SelfhstMeta {
                            has_svg: is_yes("SVG"),
                            has_png: is_yes("PNG"),
                            has_light: is_yes("Light"),
                            has_dark: is_yes("Dark"),
                        },
                    );
                }
            }
        }
        Ok((code, _)) => {
            logger::warn("icons", format!("selfh.st index.json devolvió HTTP {code}"));
        }
        Err(e) => {
            logger::warn(
                "icons",
                format!("No se pudo consultar selfh.st index.json: {e}"),
            );
        }
    }

    index
}

/// Genera candidatos de slug inteligentes (ej. "dota2" -> ["dota2", "dota-2", "dota-2-icon"]).
fn build_smart_slug_candidates(display_name: &str, target_path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut push_cand = |s: String| {
        if s.len() >= 2 && !out.contains(&s) {
            out.push(s);
        }
    };

    let split_alpha_digit = |s: &str| -> String {
        let mut r = String::new();
        let chars: Vec<char> = s.chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            if i > 0 && c.is_ascii_digit() && chars[i - 1].is_ascii_alphabetic() {
                r.push('-');
            }
            r.push(c);
        }
        r
    };

    let name_slug = to_slug_candidate(display_name);
    if name_slug.len() >= 3 {
        push_cand(name_slug.clone());
        let split_n = split_alpha_digit(&name_slug);
        if split_n != name_slug {
            push_cand(split_n);
        }
        if let Some(first) = name_slug.split('-').next() {
            if first.len() >= 4
                && first != name_slug
                && !matches!(first, "microsoft" | "google" | "windows" | "adobe")
            {
                push_cand(first.to_string());
            }
        }
    }

    let stem_slug = to_slug_candidate(&extract_exe_stem(target_path));
    if stem_slug.len() >= 3 {
        push_cand(stem_slug.clone());
        let split_s = split_alpha_digit(&stem_slug);
        if split_s != stem_slug {
            push_cand(split_s);
        }
    }

    out
}

/// Escanea accesos directos `.url` de juegos (ej. Steam `Dota 2.url` en Menú Inicio / Escritorio) en <1ms.
fn scan_game_url_shortcuts() -> Vec<String> {
    let mut names = Vec::new();
    let mut dirs_to_scan = Vec::new();
    if let Some(roaming) = dirs::config_dir() {
        dirs_to_scan.push(
            roaming
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Steam"),
        );
        dirs_to_scan.push(
            roaming
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    }
    if let Some(desktop) = dirs::desktop_dir() {
        dirs_to_scan.push(desktop);
    }
    if let Ok(public_dir) = std::env::var("PUBLIC") {
        dirs_to_scan.push(PathBuf::from(public_dir).join("Desktop"));
    }
    for dir in dirs_to_scan {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten().take(80) {
            let p = entry.path();
            let is_url = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("url"))
                .unwrap_or(false);
            if is_url {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    let clean = stem.trim();
                    if !clean.is_empty()
                        && !names.iter().any(|x: &String| x.eq_ignore_ascii_case(clean))
                    {
                        names.push(clean.to_string());
                    }
                }
            }
        }
    }
    names
}

fn push_unique(vec: &mut Vec<String>, name: &str) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return;
    }
    if !vec.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) && vec.len() < 8 {
        vec.push(trimmed.to_string());
    }
}

fn selfhst_fallback_for_rule(rule_key: &str) -> Option<String> {
    let slug = match rule_key {
        "antigravity" => "google-antigravity",
        "visual-studio-code" => "visual-studio-code",
        "terminal" => "windows-terminal",
        "powershell" => "powershell",
        "microsoft-edge" => "microsoft-edge",
        "microsoft-teams" => "microsoft-teams",
        "microsoft-outlook" => "microsoft-outlook",
        "microsoft-word" => "microsoft-word",
        "microsoft-excel" => "microsoft-excel",
        "microsoft-powerpoint" => "microsoft-powerpoint",
        "microsoft-onedrive" => "microsoft-onedrive",
        "windows-11" => "windows",
        "adobe" => "adobe",
        _ => return None,
    };
    Some(slug.to_string())
}

fn collect_targets_for_user_apps(
    pinned: &[DockItem],
    running: &[RunningWindow],
    installed: &[InstalledApp],
    game_urls: &[String],
    catalog: &RemoteCatalogIndex,
) -> (Vec<SyncTarget>, usize, usize) {
    let mut targets: HashMap<String, SyncTarget> = HashMap::new();

    // Esenciales de sistema (carpetas y explorador)
    targets.insert(
        "folder".to_string(),
        SyncTarget {
            key: "folder".to_string(),
            dash_slug: Some("folder".to_string()),
            dash_png_only: false,
            selfhst_slug: None,
            lobe_slug: None,
            simple_slug: None,
            matched_apps: vec!["Carpetas".to_string()],
        },
    );
    targets.insert(
        "windows-explorer".to_string(),
        SyncTarget {
            key: "windows-explorer".to_string(),
            dash_slug: Some("windows-explorer".to_string()),
            dash_png_only: false,
            selfhst_slug: None,
            lobe_slug: None,
            simple_slug: Some("files".to_string()),
            matched_apps: vec!["Explorador".to_string()],
        },
    );

    let mut total_programs: usize = 0;
    let mut matched_programs: usize = 0;

    let mut process_program = |display_name: &str, target_path: &str, icon_tok: Option<&str>| {
        total_programs += 1;

        // 1) Si el usuario eligió explícitamente un token `dash:<slug>`, solo usarlo directamente
        //    cuando el slug existe de verdad en los catálogos de dashboardicons.com.
        //    Si es un slug incompleto/roto (ej. `dash:dota` o `dash:anti`), NO bloquear las reglas curadas.
        if let Some(tok) = icon_tok {
            if let Some(slug) = tok.strip_prefix("dash:") {
                let clean = slug.trim().to_ascii_lowercase();
                let icon_variant = format!("{clean}-icon");
                let in_dash_svg = catalog.dash_svgs.contains(&clean);
                let in_dash_icon = catalog.dash_svgs.contains(&icon_variant);
                let in_dash_png = catalog.dash_pngs.contains(&clean);
                let in_selfhst = catalog.selfhst.contains_key(&clean);
                if !clean.is_empty() && (in_dash_svg || in_dash_icon || in_dash_png || in_selfhst) {
                    matched_programs += 1;
                    let dash_resolved = if in_dash_svg || in_dash_png {
                        Some(clean.clone())
                    } else if in_dash_icon {
                        Some(icon_variant)
                    } else {
                        None
                    };
                    let entry = targets.entry(clean.clone()).or_insert_with(|| SyncTarget {
                        key: clean.clone(),
                        dash_slug: dash_resolved,
                        dash_png_only: !in_dash_svg && !in_dash_icon && in_dash_png,
                        selfhst_slug: in_selfhst.then(|| clean.clone()),
                        lobe_slug: None,
                        simple_slug: None,
                        matched_apps: Vec::new(),
                    });
                    push_unique(&mut entry.matched_apps, display_name);
                    return;
                }
            }
        }

        // 2) Reglas curadas de alta precisión
        if let Some(rule) = match_curated_rule(display_name, target_path, icon_tok) {
            matched_programs += 1;
            let selfhst_fb = selfhst_fallback_for_rule(rule.key).or_else(|| {
                catalog
                    .selfhst
                    .contains_key(rule.key)
                    .then(|| rule.key.to_string())
            });
            let entry = targets
                .entry(rule.key.to_string())
                .or_insert_with(|| SyncTarget {
                    key: rule.key.to_string(),
                    dash_slug: rule.dash_slug.map(|s| s.to_string()),
                    dash_png_only: false,
                    selfhst_slug: selfhst_fb,
                    lobe_slug: rule.lobe_slug.map(|s| s.to_string()),
                    simple_slug: rule.simple_slug.map(|s| s.to_string()),
                    matched_apps: Vec::new(),
                });
            push_unique(&mut entry.matched_apps, display_name);
            return;
        }

        // 3) Coincidencia dinámica contra los índices reales de dashboardicons.com (homarr SVG/PNG + selfh.st)
        //    SOLO para programas presentes en la PC del usuario (incluyendo sufijo `-icon` como `dota-2-icon`).
        if !catalog.dash_svgs.is_empty() || !catalog.selfhst.is_empty() {
            let candidates = build_smart_slug_candidates(display_name, target_path);

            for cand in &candidates {
                if cand.ends_with("-light") || cand.ends_with("-dark") {
                    continue;
                }
                let icon_variant = format!("{cand}-icon");
                if catalog.dash_svgs.contains(cand) {
                    matched_programs += 1;
                    let entry = targets.entry(cand.clone()).or_insert_with(|| SyncTarget {
                        key: cand.clone(),
                        dash_slug: Some(cand.clone()),
                        dash_png_only: false,
                        selfhst_slug: None,
                        lobe_slug: None,
                        simple_slug: None,
                        matched_apps: Vec::new(),
                    });
                    push_unique(&mut entry.matched_apps, display_name);
                    return;
                }
                if catalog.dash_svgs.contains(&icon_variant) {
                    matched_programs += 1;
                    let entry = targets.entry(cand.clone()).or_insert_with(|| SyncTarget {
                        key: cand.clone(),
                        dash_slug: Some(icon_variant.clone()),
                        dash_png_only: false,
                        selfhst_slug: None,
                        lobe_slug: None,
                        simple_slug: None,
                        matched_apps: Vec::new(),
                    });
                    push_unique(&mut entry.matched_apps, display_name);
                    return;
                }
                if catalog.selfhst.contains_key(cand) {
                    matched_programs += 1;
                    let entry = targets.entry(cand.clone()).or_insert_with(|| SyncTarget {
                        key: cand.clone(),
                        dash_slug: None,
                        dash_png_only: false,
                        selfhst_slug: Some(cand.clone()),
                        lobe_slug: None,
                        simple_slug: None,
                        matched_apps: Vec::new(),
                    });
                    push_unique(&mut entry.matched_apps, display_name);
                    return;
                }
                if catalog.dash_pngs.contains(cand) {
                    matched_programs += 1;
                    let entry = targets.entry(cand.clone()).or_insert_with(|| SyncTarget {
                        key: cand.clone(),
                        dash_slug: Some(cand.clone()),
                        dash_png_only: true,
                        selfhst_slug: None,
                        lobe_slug: None,
                        simple_slug: None,
                        matched_apps: Vec::new(),
                    });
                    push_unique(&mut entry.matched_apps, display_name);
                    return;
                }
            }
        }
    };

    for item in pinned {
        if item.kind == config::DockItemKind::Separator {
            continue;
        }
        process_program(&item.name, &item.target, item.icon.as_deref());
    }

    for win in running {
        let label = win
            .exe_name
            .trim_end_matches(".exe")
            .trim_end_matches(".EXE");
        process_program(label, &win.exe_path, None);
    }

    for app in installed {
        process_program(&app.name, &app.target, None);
    }

    for game_name in game_urls {
        process_program(game_name, "", None);
    }

    let mut list: Vec<SyncTarget> = targets.into_values().collect();
    list.sort_by(|a, b| a.key.cmp(&b.key));
    (list, total_programs, matched_programs)
}

fn download_target_icons(
    client: &mut http::PooledClient,
    target: &SyncTarget,
    catalog: &RemoteCatalogIndex,
    svg_dir: &Path,
    existing: Option<&LocalIconEntry>,
    force: bool,
) -> (Option<LocalIconEntry>, usize, usize, usize) {
    let safe_key = sanitize_filename(&target.key);
    let mut color_filename = existing
        .and_then(|e| e.color_file.clone())
        .unwrap_or_else(|| format!("{safe_key}__color.svg"));
    let mut mono_filename = existing
        .and_then(|e| e.mono_file.clone())
        .unwrap_or_else(|| format!("{safe_key}__mono.svg"));

    let mut downloaded_new = 0usize;
    let mut skipped_cached = 0usize;
    let mut failed = 0usize;

    let mut source = existing
        .map(|e| e.source.clone())
        .unwrap_or_else(|| "dashboard".to_string());
    let mut has_color = !force
        && fs::metadata(svg_dir.join(&color_filename))
            .map(|m| m.is_file() && m.len() > 32)
            .unwrap_or(false);
    let mut has_mono = !force
        && fs::metadata(svg_dir.join(&mono_filename))
            .map(|m| m.is_file() && m.len() > 32)
            .unwrap_or(false);
    let mut mono_is_white = existing.map(|e| e.mono_is_white).unwrap_or(true);

    if has_color {
        skipped_cached += 1;
    } else {
        // 1) Color: dashboardicons.com (SVG -> `-icon.svg` -> PNG) -> LobeHub -> selfh.st (SVG/PNG) -> Simple Icons
        let mut color_fetched = false;
        let svg_out = format!("{safe_key}__color.svg");
        let png_out = format!("{safe_key}__color.png");

        if let Some(dash) = target.dash_slug.as_deref() {
            if !target.dash_png_only {
                let path = format!("/gh/homarr-labs/dashboard-icons/svg/{dash}.svg");
                if let Ok((200, body)) = client.get_text("cdn.jsdelivr.net", &path, 512 * 1024) {
                    if is_valid_svg(&body)
                        && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                    {
                        color_filename = svg_out.clone();
                        source = "dashboard".to_string();
                        has_color = true;
                        color_fetched = true;
                        downloaded_new += 1;
                    }
                }
                if !color_fetched && !dash.ends_with("-icon") {
                    let alt_path = format!("/gh/homarr-labs/dashboard-icons/svg/{dash}-icon.svg");
                    if let Ok((200, body)) =
                        client.get_text("cdn.jsdelivr.net", &alt_path, 512 * 1024)
                    {
                        if is_valid_svg(&body)
                            && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                        {
                            color_filename = svg_out.clone();
                            source = "dashboard".to_string();
                            has_color = true;
                            color_fetched = true;
                            downloaded_new += 1;
                        }
                    }
                }
            }
            if !color_fetched {
                let png_path = format!("/gh/homarr-labs/dashboard-icons/png/{dash}.png");
                if let Ok((200, bytes)) =
                    client.get_bytes("cdn.jsdelivr.net", &png_path, 1024 * 1024)
                {
                    if is_valid_png(&bytes) && fs::write(svg_dir.join(&png_out), &bytes).is_ok() {
                        color_filename = png_out.clone();
                        source = "dashboard".to_string();
                        has_color = true;
                        color_fetched = true;
                        downloaded_new += 1;
                    }
                }
            }
        }

        if !color_fetched {
            if let Some(lobe) = target.lobe_slug.as_deref() {
                let path = format!("/npm/@lobehub/icons-static-svg@latest/icons/{lobe}.svg");
                if let Ok((200, body)) = client.get_text("cdn.jsdelivr.net", &path, 512 * 1024) {
                    if is_valid_svg(&body)
                        && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                    {
                        color_filename = svg_out.clone();
                        source = "lobe".to_string();
                        has_color = true;
                        color_fetched = true;
                        downloaded_new += 1;
                    }
                }
            }
        }

        if !color_fetched {
            if let Some(sh) = target.selfhst_slug.as_deref() {
                let meta = catalog.selfhst.get(sh);
                if meta.map(|m| m.has_svg).unwrap_or(true) {
                    let path = format!("/gh/selfhst/icons/svg/{sh}.svg");
                    if let Ok((200, body)) = client.get_text("cdn.jsdelivr.net", &path, 512 * 1024)
                    {
                        if is_valid_svg(&body)
                            && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                        {
                            color_filename = svg_out.clone();
                            source = "selfhst".to_string();
                            has_color = true;
                            color_fetched = true;
                            downloaded_new += 1;
                        }
                    }
                }
                if !color_fetched && meta.map(|m| m.has_png).unwrap_or(true) {
                    let path = format!("/gh/selfhst/icons/png/{sh}.png");
                    if let Ok((200, bytes)) =
                        client.get_bytes("cdn.jsdelivr.net", &path, 1024 * 1024)
                    {
                        if is_valid_png(&bytes) && fs::write(svg_dir.join(&png_out), &bytes).is_ok()
                        {
                            color_filename = png_out.clone();
                            source = "selfhst".to_string();
                            has_color = true;
                            color_fetched = true;
                            downloaded_new += 1;
                        }
                    }
                }
            }
        }

        if !color_fetched {
            if let Some(simple) = target.simple_slug.as_deref() {
                let path = format!("/{simple}?viewbox=auto");
                if let Ok((200, body)) = client.get_text("cdn.simpleicons.org", &path, 256 * 1024) {
                    if is_valid_svg(&body)
                        && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                    {
                        color_filename = svg_out.clone();
                        source = "simple".to_string();
                        has_color = true;
                        color_fetched = true;
                        downloaded_new += 1;
                    }
                }
            }
        }

        if !color_fetched {
            failed += 1;
        }
    }

    if has_mono {
        skipped_cached += 1;
    } else {
        // 2) Silueta Minimalista (Blanco sólido puro):
        //    Simple Icons (/ffffff) -> dashboardicons `-light`/`-mono` -> LobeHub mono -> selfh.st `-light`
        let mut mono_fetched = false;
        let svg_out = format!("{safe_key}__mono.svg");
        let png_out = format!("{safe_key}__mono.png");

        if let Some(simple) = target.simple_slug.as_deref() {
            let path = format!("/{simple}/ffffff?viewbox=auto");
            if let Ok((200, body)) = client.get_text("cdn.simpleicons.org", &path, 256 * 1024) {
                if is_valid_svg(&body) && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                {
                    mono_filename = svg_out.clone();
                    has_mono = true;
                    mono_is_white = true;
                    mono_fetched = true;
                    downloaded_new += 1;
                }
            }
        }

        if !mono_fetched {
            if let Some(dash) = target.dash_slug.as_deref() {
                for suffix in ["-light", "-mono", "-dark"] {
                    let cand = format!("{dash}{suffix}");
                    if catalog.dash_svgs.is_empty() || catalog.dash_svgs.contains(&cand) {
                        let path = format!("/gh/homarr-labs/dashboard-icons/svg/{cand}.svg");
                        if let Ok((200, body)) =
                            client.get_text("cdn.jsdelivr.net", &path, 512 * 1024)
                        {
                            if is_valid_svg(&body)
                                && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                            {
                                mono_filename = svg_out.clone();
                                has_mono = true;
                                mono_is_white = suffix == "-light";
                                mono_fetched = true;
                                downloaded_new += 1;
                                break;
                            }
                        }
                    }
                }
            }
        }

        if !mono_fetched {
            if let Some(lobe) = target.lobe_slug.as_deref() {
                let base_lobe = lobe.trim_end_matches("-color");
                let path = format!("/npm/@lobehub/icons-static-svg@latest/icons/{base_lobe}.svg");
                if let Ok((200, body)) = client.get_text("cdn.jsdelivr.net", &path, 512 * 1024) {
                    if is_valid_svg(&body)
                        && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                    {
                        mono_filename = svg_out.clone();
                        has_mono = true;
                        mono_is_white = false; // lobe mono viene en negro/currentColor -> CSS lo invierte a blanco sólido
                        mono_fetched = true;
                        downloaded_new += 1;
                    }
                }
            }
        }

        if !mono_fetched {
            if let Some(sh) = target.selfhst_slug.as_deref() {
                let meta = catalog.selfhst.get(sh);
                let variants: &[(&str, bool, bool)] = &[
                    ("-light", meta.map(|m| m.has_light).unwrap_or(false), true),
                    ("-dark", meta.map(|m| m.has_dark).unwrap_or(false), false),
                ];
                for &(suffix, available, is_white) in variants {
                    if !available || has_mono {
                        continue;
                    }
                    if meta.map(|m| m.has_svg).unwrap_or(false) {
                        let path = format!("/gh/selfhst/icons/svg/{sh}{suffix}.svg");
                        if let Ok((200, body)) =
                            client.get_text("cdn.jsdelivr.net", &path, 512 * 1024)
                        {
                            if is_valid_svg(&body)
                                && fs::write(svg_dir.join(&svg_out), body.as_bytes()).is_ok()
                            {
                                mono_filename = svg_out.clone();
                                has_mono = true;
                                mono_is_white = is_white;
                                downloaded_new += 1;
                                break;
                            }
                        }
                    }
                    if !has_mono && meta.map(|m| m.has_png).unwrap_or(false) {
                        let path = format!("/gh/selfhst/icons/png/{sh}{suffix}.png");
                        if let Ok((200, bytes)) =
                            client.get_bytes("cdn.jsdelivr.net", &path, 1024 * 1024)
                        {
                            if is_valid_png(&bytes)
                                && fs::write(svg_dir.join(&png_out), &bytes).is_ok()
                            {
                                mono_filename = png_out.clone();
                                has_mono = true;
                                mono_is_white = is_white;
                                downloaded_new += 1;
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    if !has_color && !has_mono {
        return (None, downloaded_new, skipped_cached, failed);
    }

    let entry = LocalIconEntry {
        key: target.key.clone(),
        dash_slug: target.dash_slug.clone(),
        source,
        color_file: if has_color {
            Some(color_filename)
        } else {
            None
        },
        mono_file: if has_mono { Some(mono_filename) } else { None },
        mono_is_white,
        matched_apps: target.matched_apps.clone(),
    };

    (Some(entry), downloaded_new, skipped_cached, failed)
}

/// Escanea los programas reales de esta PC (fijados + activos + instalados + juegos Steam `.url`),
/// consulta las fuentes de dashboardicons.com (`homarr-labs` + `selfh.st` + `LobeHub` + `Simple Icons`)
/// y descarga localmente SOLO los iconos correspondientes a esos programas.
pub fn sync_local_icon_pack(
    pinned_items: Vec<DockItem>,
    force_redownload: bool,
) -> Result<IconPackSyncReport, String> {
    let svg_dir = svg_cache_dir();
    fs::create_dir_all(&svg_dir)
        .map_err(|e| format!("No se pudo crear carpeta local de iconos: {e}"))?;

    let running = windows_tracker::list_running_windows();
    let installed = installed_apps::scan_installed_apps();
    let game_urls = scan_game_url_shortcuts();

    let mut index_client = http::PooledClient::new()?;
    let catalog = fetch_remote_catalog_index(&mut index_client);
    drop(index_client);

    let (targets, detected_programs, matched_programs) =
        collect_targets_for_user_apps(&pinned_items, &running, &installed, &game_urls, &catalog);

    let old_manifest = load_manifest();
    let mut new_entries: HashMap<String, LocalIconEntry> = HashMap::new();

    let downloaded_total = Mutex::new(0usize);
    let skipped_total = Mutex::new(0usize);
    let failed_total = Mutex::new(0usize);
    let results: Mutex<Vec<(LocalIconEntry, usize)>> = Mutex::new(Vec::new());
    let failed_keys: Mutex<Vec<String>> = Mutex::new(Vec::new());

    // Descarga paralela controlada (hasta 4 hilos keep-alive) para completar en ~1-2 segundos
    let worker_count = 4usize.min(targets.len().max(1));
    let chunk_size = targets.len().div_ceil(worker_count);

    std::thread::scope(|s| {
        for chunk in targets.chunks(chunk_size.max(1)) {
            let idx_ref = &catalog;
            let svg_dir_ref = &svg_dir;
            let old_entries_ref = &old_manifest.entries;
            let dl_ref = &downloaded_total;
            let sk_ref = &skipped_total;
            let fl_ref = &failed_total;
            let res_ref = &results;
            let fk_ref = &failed_keys;

            s.spawn(move || {
                let Ok(mut client) = http::PooledClient::new() else {
                    if let Ok(mut f) = fl_ref.lock() {
                        *f += chunk.len();
                    }
                    return;
                };
                for target in chunk {
                    let prev = old_entries_ref.get(&target.key);
                    let (entry_opt, dl, sk, fl) = download_target_icons(
                        &mut client,
                        target,
                        idx_ref,
                        svg_dir_ref,
                        prev,
                        force_redownload,
                    );
                    if let Ok(mut d) = dl_ref.lock() {
                        *d += dl;
                    }
                    if let Ok(mut s_cnt) = sk_ref.lock() {
                        *s_cnt += sk;
                    }
                    if let Ok(mut f) = fl_ref.lock() {
                        *f += fl;
                    }
                    if let Some(entry) = entry_opt {
                        if let Ok(mut r) = res_ref.lock() {
                            r.push((entry, dl));
                        }
                    } else if let Ok(mut fk) = fk_ref.lock() {
                        fk.push(target.key.clone());
                    }
                }
            });
        }
    });

    let mut fresh_keys: HashSet<String> = HashSet::new();
    let mut claimed_apps: HashSet<String> = HashSet::new();
    let mut newly_downloaded_keys: Vec<String> = Vec::new();

    if let Ok(list) = results.into_inner() {
        for (entry, dl) in list {
            fresh_keys.insert(entry.key.clone());
            for app in &entry.matched_apps {
                claimed_apps.insert(app.trim().to_ascii_lowercase());
            }
            if dl > 0 {
                newly_downloaded_keys.push(entry.key.clone());
            }
            new_entries.insert(entry.key.clone(), entry);
        }
    }

    // Preservar iconos personalizados previos que sigan en disco, limpiando asociaciones obsoletas
    // (ej. si antes `google-gemini` reclamaba `Antigravity`, ahora lo reclama `antigravity`).
    for (key, mut old_entry) in old_manifest.entries {
        if fresh_keys.contains(&key) {
            continue;
        }
        let color_ok = old_entry
            .color_file
            .as_ref()
            .map(|f| svg_dir.join(f).is_file())
            .unwrap_or(false);
        let mono_ok = old_entry
            .mono_file
            .as_ref()
            .map(|f| svg_dir.join(f).is_file())
            .unwrap_or(false);
        if !color_ok && !mono_ok {
            continue;
        }
        old_entry
            .matched_apps
            .retain(|app| !claimed_apps.contains(&app.trim().to_ascii_lowercase()));
        new_entries.insert(key, old_entry);
    }

    let now_iso = Utc::now().to_rfc3339();
    let manifest = IconPackManifest {
        schema_version: ICON_PACK_SCHEMA_VERSION,
        updated_at: Some(now_iso.clone()),
        detected_programs,
        entries: new_entries,
    };
    save_manifest(&manifest)?;

    let bundle = get_local_icon_pack_bundle();
    let dl_new = downloaded_total.into_inner().unwrap_or(0);
    let sk_cnt = skipped_total.into_inner().unwrap_or(0);
    let fl_cnt = failed_total.into_inner().unwrap_or(0);
    let failed_list = failed_keys.into_inner().unwrap_or_default();
    newly_downloaded_keys.sort();

    logger::info(
        "icons",
        format!(
            "Iconos sincronizados (v{}): nuevos={dl_new} {:?}, cacheados={sk_cnt}, fallos={fl_cnt} {:?}, catalogo=(dash_svg={}, dash_png={}, selfhst={}), objetivos={}, programas_detectados={detected_programs}, total_local={} ({} KB)",
            ICON_PACK_SCHEMA_VERSION,
            newly_downloaded_keys,
            failed_list,
            catalog.dash_svgs.len(),
            catalog.dash_pngs.len(),
            catalog.selfhst.len(),
            targets.len(),
            bundle.synced_count,
            bundle.disk_kb
        ),
    );

    Ok(IconPackSyncReport {
        downloaded_new: dl_new,
        skipped_cached: sk_cnt,
        failed: fl_cnt,
        detected_programs,
        matched_programs,
        total_cached: bundle.synced_count,
        disk_kb: bundle.disk_kb,
        updated_at: now_iso,
        bundle,
    })
}

/// Descarga y guarda localmente un icono individual de dashboardicons.com (homarr, selfh.st o LobeHub)
/// cuando el usuario lo elige manualmente.
pub fn cache_single_dashboard_icon(slug: &str) -> Result<LocalIconPackBundle, String> {
    let clean = sanitize_filename(slug.trim());
    if clean.is_empty() {
        return Err("Slug de icono vacío".to_string());
    }
    let svg_dir = svg_cache_dir();
    fs::create_dir_all(&svg_dir).map_err(|e| format!("No se pudo crear carpeta de iconos: {e}"))?;

    let mut client = http::PooledClient::new()?;
    let target = SyncTarget {
        key: clean.clone(),
        dash_slug: Some(clean.clone()),
        dash_png_only: false,
        selfhst_slug: Some(clean.clone()),
        lobe_slug: Some(format!("{clean}-color")),
        simple_slug: None,
        matched_apps: vec![clean.clone()],
    };
    let mut manifest = load_manifest();
    let prev = manifest.entries.get(&clean).cloned();
    let empty_catalog = RemoteCatalogIndex::default();
    let (entry_opt, _, _, _) = download_target_icons(
        &mut client,
        &target,
        &empty_catalog,
        &svg_dir,
        prev.as_ref(),
        false,
    );
    if let Some(entry) = entry_opt {
        manifest.entries.insert(entry.key.clone(), entry);
        let _ = save_manifest(&manifest);
        Ok(get_local_icon_pack_bundle())
    } else {
        Err(format!(
            "El icono \"{clean}\" no existe en dashboardicons.com"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DockItemKind;

    #[test]
    fn resolves_dota2_and_antigravity_even_with_broken_dash_tokens_and_steam_path() {
        let pinned = vec![
            DockItem {
                id: "1".to_string(),
                name: "Dota2".to_string(),
                target: r"C:\Users\Demo\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Steam\Dota2.exe".to_string(),
                args: None,
                icon: Some("dash:dota".to_string()),
                kind: DockItemKind::App,
            },
            DockItem {
                id: "2".to_string(),
                name: "Antigravity IDE".to_string(),
                target: r"C:\Users\Demo\AppData\Local\Programs\Antigravity IDE\Antigravity IDE.exe".to_string(),
                args: None,
                icon: Some("dash:anti".to_string()),
                kind: DockItemKind::App,
            },
            DockItem {
                id: "3".to_string(),
                name: "Discord".to_string(),
                target: r"C:\Users\Demo\OneDrive\Desktop\Discord.exe".to_string(),
                args: None,
                icon: None,
                kind: DockItemKind::App,
            },
        ];

        let catalog = RemoteCatalogIndex::default();
        let game_urls = vec!["Dota 2".to_string()];
        let (targets, _, _) =
            collect_targets_for_user_apps(&pinned, &[], &[], &game_urls, &catalog);

        let dota = targets
            .iter()
            .find(|t| t.key == "dota-2")
            .expect("dota-2 target missing");
        assert_eq!(dota.dash_slug.as_deref(), Some("dota-2-icon"));
        assert_eq!(dota.simple_slug.as_deref(), Some("dota2"));
        assert!(dota
            .matched_apps
            .iter()
            .any(|a| a.eq_ignore_ascii_case("Dota2")));

        let agy = targets
            .iter()
            .find(|t| t.key == "antigravity")
            .expect("antigravity target missing");
        assert_eq!(agy.lobe_slug.as_deref(), Some("antigravity-color"));
        assert_eq!(agy.selfhst_slug.as_deref(), Some("google-antigravity"));
        assert!(agy
            .matched_apps
            .iter()
            .any(|a| a.eq_ignore_ascii_case("Antigravity IDE")));

        assert!(targets.iter().all(|t| t.key != "dota" && t.key != "anti"));
        assert!(
            targets.iter().all(|t| t.key != "steam"),
            "Dota2 under Steam folder must not be hijacked by steam"
        );
        assert!(
            targets.iter().all(|t| t.key != "microsoft-onedrive"),
            "Discord under OneDrive must not be hijacked"
        );
        assert!(targets.iter().any(|t| t.key == "discord"));
    }
}
