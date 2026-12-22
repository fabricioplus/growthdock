// Librerías de iconos SVG integradas en GrowthDock:
// 1. Dashboard Icons (homarr-labs/dashboard-icons · dashboardicons.com · 3,800+ SVGs)
// 2. Oficiales IA (lobehub/lobe-icons · MIT)
// 3. Apps / Marcas Oficiales (simple-icons/simple-icons · CC0)
// 4. Pixel Art (hackernoon/pixel-icon-library · CC BY 4.0)
// 5. Moderno Offline (37 SVG artesanales integrados)

export const ICON_STYLE_TABS = [
  { id: "dashboard", label: "Dashboard Icons" },
  { id: "ia-official", label: "IA Oficiales" },
  { id: "brands", label: "Apps / Marcas" },
  { id: "pixel", label: "Pixel Art (HN)" },
  { id: "modern", label: "Moderno Offline" },
];

export const ICON_THEMES = [
  {
    id: "original",
    label: "Originales (Iconos de Windows / Elegidos)",
    desc: "Muestra el icono nativo limpio de cada programa o el icono personalizado elegido.",
  },
  {
    id: "dashboard-color",
    label: "Dashboard Icons · Color (dashboardicons.com)",
    desc: "Usa solo los iconos vectoriales de tus programas detectados descargados localmente desde dashboardicons.com.",
  },
  {
    id: "minimal-white",
    label: "Minimalista · Blanco sólido",
    desc: "Siluetas minimalistas en blanco sólido uniforme (#FFFFFF) para todos los iconos del dock.",
  },
  {
    id: "minimal-dark",
    label: "Minimalista · Oscuro sólido",
    desc: "Siluetas minimalistas en tono oscuro sólido (ideal para temas claros como Frosted Aero).",
  },
  {
    id: "pixel-art",
    label: "Pixel Art Retro (HackerNoon)",
    desc: "Transforma el estilo de los iconos del dock a estética retro pixel art.",
  },
  {
    id: "neon-glow",
    label: "Neón · Cyber Glow",
    desc: "Iconos vectoriales con aura neón sincronizada con el color de acento activo.",
  },
];

export const ICON_CATEGORIES = [
  { id: "all", label: "Todos" },
  { id: "ia", label: "IA & Agentes" },
  { id: "dev", label: "Desarrollo" },
  { id: "sistema", label: "Sistema" },
  { id: "web", label: "Web & Social" },
  { id: "media", label: "Media & Prod." },
];

// ==================== 0. DASHBOARD ICONS (homarr-labs/dashboard-icons · dashboardicons.com) ====================
const DASHBOARD_CDN = "https://cdn.jsdelivr.net/gh/homarr-labs/dashboard-icons/svg";

export const DASHBOARD_ICONS = [
  // IA & Agentes
  { slug: "openai", label: "OpenAI / Codex", category: "ia", light: true, dark: false, keywords: "openai codex chatgpt gpt ia" },
  { slug: "chatgpt", label: "ChatGPT", category: "ia", light: false, dark: false, keywords: "chatgpt openai bot ia" },
  { slug: "claude-ai", label: "Claude / Claude Code", category: "ia", light: true, dark: true, keywords: "claude anthropic code ia" },
  { slug: "anthropic", label: "Anthropic", category: "ia", light: true, dark: true, keywords: "anthropic claude ia" },
  { slug: "google-gemini", label: "Google Gemini", category: "ia", light: false, dark: false, keywords: "gemini google ia" },
  { slug: "antigravity", label: "Antigravity (Google)", category: "ia", light: true, dark: true, token: "lobe:antigravity-color", url: "https://cdn.jsdelivr.net/npm/@lobehub/icons-static-svg@latest/icons/antigravity-color.svg", keywords: "antigravity agy google ide agente ia" },
  { slug: "cursor", label: "Cursor", category: "ia", light: true, dark: true, token: "lobe:cursor", url: "https://cdn.jsdelivr.net/npm/@lobehub/icons-static-svg@latest/icons/cursor.svg", mono: true, keywords: "cursor ide editor ia" },
  { slug: "windsurf", label: "Windsurf", category: "ia", light: true, dark: true, token: "lobe:windsurf", url: "https://cdn.jsdelivr.net/npm/@lobehub/icons-static-svg@latest/icons/windsurf.svg", mono: true, keywords: "windsurf codeium ide editor ia" },
  { slug: "perplexity", label: "Perplexity", category: "ia", light: true, dark: true, keywords: "perplexity buscador ia" },
  { slug: "ollama", label: "Ollama", category: "ia", light: false, dark: true, keywords: "ollama local llm ia" },
  { slug: "deepseek", label: "DeepSeek", category: "ia", light: false, dark: false, keywords: "deepseek ia" },
  { slug: "grok", label: "Grok (xAI)", category: "ia", light: false, dark: true, keywords: "grok xai ia" },
  { slug: "github-copilot", label: "GitHub Copilot", category: "ia", light: false, dark: true, keywords: "copilot github ia" },
  { slug: "n8n", label: "n8n", category: "ia", light: false, dark: false, keywords: "n8n automatizacion workflows" },
  // Web & Social
  { slug: "brave", label: "Brave", category: "web", light: false, dark: false, keywords: "brave navegador browser" },
  { slug: "google-chrome", label: "Google Chrome", category: "web", light: false, dark: false, keywords: "chrome google navegador browser" },
  { slug: "firefox", label: "Firefox", category: "web", light: false, dark: false, keywords: "firefox mozilla navegador browser" },
  { slug: "microsoft-edge", label: "Microsoft Edge", category: "web", light: false, dark: false, keywords: "edge msedge microsoft navegador browser" },
  { slug: "opera", label: "Opera", category: "web", light: false, dark: false, keywords: "opera gx navegador" },
  { slug: "vivaldi", label: "Vivaldi", category: "web", light: false, dark: false, keywords: "vivaldi navegador" },
  { slug: "discord", label: "Discord", category: "web", light: false, dark: false, keywords: "discord chat voz gaming" },
  { slug: "whatsapp", label: "WhatsApp", category: "web", light: false, dark: false, keywords: "whatsapp mensajes chat" },
  { slug: "telegram", label: "Telegram", category: "web", light: false, dark: false, keywords: "telegram mensajes chat" },
  { slug: "slack", label: "Slack", category: "web", light: false, dark: false, keywords: "slack equipo trabajo chat" },
  { slug: "microsoft-teams", label: "Microsoft Teams", category: "web", light: false, dark: false, keywords: "teams microsoft reuniones chat" },
  { slug: "zoom", label: "Zoom", category: "web", light: false, dark: false, keywords: "zoom video reuniones" },
  { slug: "signal", label: "Signal", category: "web", light: false, dark: false, keywords: "signal mensajes chat" },
  { slug: "facebook-messenger", label: "Messenger", category: "web", light: false, dark: false, keywords: "messenger facebook chat" },
  { slug: "gmail", label: "Gmail", category: "web", light: false, dark: false, keywords: "gmail correo email google" },
  { slug: "microsoft-outlook", label: "Outlook", category: "web", light: false, dark: true, keywords: "outlook correo email microsoft" },
  { slug: "google-drive", label: "Google Drive", category: "web", light: false, dark: false, keywords: "drive nube archivos google" },
  { slug: "google-calendar", label: "Google Calendar", category: "web", light: false, dark: false, keywords: "calendar calendario google" },
  { slug: "google-meet", label: "Google Meet", category: "web", light: false, dark: false, keywords: "meet video reuniones google" },
  { slug: "google-docs", label: "Google Docs", category: "web", light: false, dark: false, keywords: "docs documentos google" },
  { slug: "google-sheets", label: "Google Sheets", category: "web", light: false, dark: false, keywords: "sheets hojas calculo excel google" },
  { slug: "reddit", label: "Reddit", category: "web", light: false, dark: false, keywords: "reddit foro comunidad" },
  { slug: "x", label: "X / Twitter", category: "web", light: true, dark: false, keywords: "twitter x social" },
  { slug: "instagram", label: "Instagram", category: "web", light: false, dark: false, keywords: "instagram fotos social" },
  { slug: "facebook", label: "Facebook", category: "web", light: false, dark: false, keywords: "facebook social" },
  { slug: "linkedin", label: "LinkedIn", category: "web", light: false, dark: false, keywords: "linkedin trabajo red" },
  // Desarrollo
  { slug: "visual-studio-code", label: "VS Code", category: "dev", light: false, dark: false, keywords: "vscode visual studio code editor ide" },
  { slug: "github", label: "GitHub", category: "dev", light: true, dark: false, keywords: "github git codigo repo" },
  { slug: "git", label: "Git", category: "dev", light: false, dark: false, keywords: "git bash control versiones" },
  { slug: "docker", label: "Docker", category: "dev", light: false, dark: false, keywords: "docker desktop contenedores" },
  { slug: "terminal", label: "Terminal", category: "dev", light: false, dark: false, keywords: "terminal wt cmd consola shell" },
  { slug: "powershell", label: "PowerShell", category: "dev", light: false, dark: true, keywords: "powershell pwsh consola shell" },
  { slug: "postman", label: "Postman", category: "dev", light: true, dark: true, keywords: "postman api rest http" },
  { slug: "python", label: "Python", category: "dev", light: false, dark: false, keywords: "python codigo py" },
  { slug: "rust", label: "Rust", category: "dev", light: false, dark: true, keywords: "rust cargo lenguaje" },
  { slug: "nodejs", label: "Node.js", category: "dev", light: false, dark: false, keywords: "node nodejs npm javascript" },
  { slug: "neovim", label: "Neovim", category: "dev", light: true, dark: true, keywords: "neovim nvim vim editor" },
  { slug: "alacritty", label: "Alacritty", category: "dev", light: false, dark: false, keywords: "alacritty terminal" },
  { slug: "intellij", label: "IntelliJ IDEA", category: "dev", light: false, dark: false, keywords: "intellij idea java jetbrains ide" },
  { slug: "jetbrains-toolbox", label: "JetBrains", category: "dev", light: false, dark: false, keywords: "jetbrains toolbox pycharm webstorm rider" },
  { slug: "sublime-merge", label: "Sublime", category: "dev", light: false, dark: false, keywords: "sublime text merge editor" },
  { slug: "pgadmin", label: "pgAdmin", category: "dev", light: false, dark: false, keywords: "pgadmin postgres base datos sql" },
  { slug: "cloudflare", label: "Cloudflare", category: "dev", light: false, dark: false, keywords: "cloudflare dns cdn workers" },
  { slug: "vercel", label: "Vercel", category: "dev", light: true, dark: false, keywords: "vercel deploy nextjs" },
  { slug: "supabase", label: "Supabase", category: "dev", light: false, dark: false, keywords: "supabase postgres base datos" },
  { slug: "stripe", label: "Stripe", category: "dev", light: true, dark: true, keywords: "stripe pagos" },
  { slug: "linear", label: "Linear", category: "dev", light: false, dark: true, keywords: "linear tareas proyectos" },
  { slug: "jira", label: "Jira", category: "dev", light: false, dark: false, keywords: "jira atlassian proyectos" },
  { slug: "grafana", label: "Grafana", category: "dev", light: false, dark: false, keywords: "grafana metricas monitoreo" },
  { slug: "code", label: "Código / IDE", category: "dev", light: false, dark: false, keywords: "code editor ide programacion" },
  // Media, Diseño, Gaming y Productividad
  { slug: "spotify", label: "Spotify", category: "media", light: true, dark: true, keywords: "spotify musica audio" },
  { slug: "youtube", label: "YouTube", category: "media", light: false, dark: false, keywords: "youtube video streaming" },
  { slug: "youtube-music", label: "YouTube Music", category: "media", light: false, dark: false, keywords: "youtube music musica audio" },
  { slug: "twitch", label: "Twitch", category: "media", light: false, dark: false, keywords: "twitch stream vivo" },
  { slug: "netflix", label: "Netflix", category: "media", light: false, dark: false, keywords: "netflix series peliculas" },
  { slug: "prime-video", label: "Prime Video", category: "media", light: true, dark: true, keywords: "prime amazon video peliculas" },
  { slug: "notion", label: "Notion", category: "media", light: true, dark: false, keywords: "notion notas wiki" },
  { slug: "obsidian", label: "Obsidian", category: "media", light: false, dark: false, keywords: "obsidian notas markdown" },
  { slug: "figma", label: "Figma", category: "media", light: false, dark: false, keywords: "figma diseno ui prototipos" },
  { slug: "blender", label: "Blender", category: "media", light: false, dark: false, keywords: "blender 3d modelado" },
  { slug: "adobe", label: "Adobe", category: "media", light: false, dark: false, keywords: "adobe photoshop premiere illustrator creative cloud" },
  { slug: "photopea", label: "Photopea / Foto", category: "media", light: false, dark: false, keywords: "photopea photoshop editar fotos" },
  { slug: "microsoft-word", label: "Word", category: "media", light: false, dark: false, keywords: "word winword documentos office" },
  { slug: "microsoft-excel", label: "Excel", category: "media", light: false, dark: false, keywords: "excel hojas calculo office" },
  { slug: "microsoft-powerpoint", label: "PowerPoint", category: "media", light: false, dark: false, keywords: "powerpoint presentaciones office" },
  { slug: "evernote", label: "Evernote", category: "media", light: false, dark: false, keywords: "evernote notas" },
  { slug: "atlassian-trello", label: "Trello", category: "media", light: false, dark: false, keywords: "trello tablero tareas" },
  { slug: "miro", label: "Miro", category: "media", light: false, dark: false, keywords: "miro pizarra diagramas" },
  { slug: "steam", label: "Steam", category: "media", light: false, dark: false, keywords: "steam juegos gaming" },
  { slug: "dota-2-icon", label: "Dota 2", category: "media", light: false, dark: false, keywords: "dota dota2 juegos gaming steam moba" },
  { slug: "epic-games", label: "Epic Games", category: "media", light: true, dark: false, keywords: "epic games launcher juegos" },
  { slug: "xbox-game-pass", label: "Xbox", category: "media", light: false, dark: false, keywords: "xbox gaming juegos microsoft" },
  { slug: "plex", label: "Plex", category: "media", light: true, dark: false, keywords: "plex media peliculas servidor" },
  { slug: "jellyfin", label: "Jellyfin", category: "media", light: false, dark: false, keywords: "jellyfin media peliculas servidor" },
  { slug: "music", label: "Música", category: "media", light: false, dark: false, keywords: "musica audio reproductor" },
  { slug: "video", label: "Video / Reproductor", category: "media", light: false, dark: false, keywords: "video peliculas reproductor vlc mpv" },
  // Sistema y Utilidades
  { slug: "windows-explorer", label: "Explorador", category: "sistema", light: false, dark: false, keywords: "explorer explorador archivos carpetas windows" },
  { slug: "folder", label: "Carpeta", category: "sistema", light: false, dark: false, keywords: "folder carpeta directorio archivos" },
  { slug: "windows-11", label: "Windows 11", category: "sistema", light: false, dark: false, keywords: "windows sistema inicio configuracion" },
  { slug: "microsoft-onedrive", label: "OneDrive", category: "sistema", light: false, dark: false, keywords: "onedrive nube microsoft archivos" },
  { slug: "dropbox", label: "Dropbox", category: "sistema", light: false, dark: false, keywords: "dropbox nube archivos" },
  { slug: "tailscale", label: "Tailscale", category: "sistema", light: true, dark: false, keywords: "tailscale vpn red" },
  { slug: "bitwarden", label: "Bitwarden", category: "sistema", light: false, dark: false, keywords: "bitwarden contraseñas claves seguridad" },
  { slug: "1password", label: "1Password", category: "sistema", light: false, dark: true, keywords: "1password contraseñas claves" },
  { slug: "keepassxc", label: "KeePassXC", category: "sistema", light: false, dark: false, keywords: "keepass keepassxc contraseñas" },
  { slug: "7zip", label: "7-Zip / WinRAR", category: "sistema", light: false, dark: false, keywords: "7zip 7z winrar comprimir archivos" },
  { slug: "anydesk", label: "AnyDesk", category: "sistema", light: false, dark: false, keywords: "anydesk remoto escritorio" },
  { slug: "rustdesk", label: "RustDesk", category: "sistema", light: false, dark: false, keywords: "rustdesk remoto escritorio" },
  { slug: "nordvpn", label: "NordVPN", category: "sistema", light: false, dark: false, keywords: "nordvpn vpn seguridad" },
  { slug: "proton-vpn", label: "Proton VPN", category: "sistema", light: false, dark: false, keywords: "proton vpn seguridad" },
  { slug: "qbittorrent", label: "qBittorrent", category: "sistema", light: false, dark: false, keywords: "qbittorrent torrent descargas" },
  { slug: "home-assistant", label: "Home Assistant", category: "sistema", light: false, dark: false, keywords: "home assistant domotica casa" },
  { slug: "proxmox", label: "Proxmox", category: "sistema", light: true, dark: false, keywords: "proxmox servidor vm" },
  { slug: "portainer", label: "Portainer", category: "sistema", light: false, dark: true, keywords: "portainer docker servidor" },
  { slug: "nvidia", label: "NVIDIA", category: "sistema", light: false, dark: false, keywords: "nvidia geforce gpu grafica" },
  { slug: "amd", label: "AMD", category: "sistema", light: true, dark: false, keywords: "amd radeon gpu grafica" },
  { slug: "logitech", label: "Logitech G HUB", category: "sistema", light: true, dark: false, keywords: "logitech ghub mouse teclado" },
];

// ==================== 1. LOGOS OFICIALES DE IA (lobehub/lobe-icons) ====================
const LOBE_CDN = "https://cdn.jsdelivr.net/npm/@lobehub/icons-static-svg@latest/icons";

export const LOBE_AI_ICONS = [
  { slug: "openai", label: "OpenAI / Codex", mono: true, keywords: "openai codex chatgpt gpt" },
  { slug: "claude-color", label: "Claude / Claude Code", mono: false, keywords: "claude code anthropic" },
  { slug: "anthropic", label: "Anthropic", mono: true, keywords: "anthropic claude" },
  { slug: "gemini-color", label: "Google Gemini", mono: false, keywords: "gemini google ia" },
  { slug: "antigravity-color", label: "Antigravity (Google)", mono: false, keywords: "antigravity agy google ide agente ia" },
  { slug: "cursor", label: "Cursor", mono: true, keywords: "cursor ide editor ia" },
  { slug: "windsurf", label: "Windsurf", mono: true, keywords: "windsurf codeium ide" },
  { slug: "githubcopilot", label: "GitHub Copilot", mono: true, keywords: "copilot github ia" },
  { slug: "perplexity-color", label: "Perplexity", mono: false, keywords: "perplexity buscador ia" },
  { slug: "deepseek-color", label: "DeepSeek", mono: false, keywords: "deepseek ia" },
  { slug: "ollama", label: "Ollama", mono: true, keywords: "ollama local llm" },
  { slug: "lmstudio", label: "LM Studio", mono: true, keywords: "lmstudio local llm" },
  { slug: "grok", label: "Grok (xAI)", mono: true, keywords: "grok xai elon" },
  { slug: "mistral-color", label: "Mistral AI", mono: false, keywords: "mistral ia" },
  { slug: "meta-color", label: "Meta AI", mono: false, keywords: "meta llama ia" },
  { slug: "huggingface-color", label: "Hugging Face", mono: false, keywords: "huggingface modelos" },
  { slug: "aistudio", label: "Google AI Studio", mono: true, keywords: "google ai studio gemini" },
  { slug: "notebooklm", label: "NotebookLM", mono: true, keywords: "notebooklm google notas" },
  { slug: "midjourney", label: "Midjourney", mono: true, keywords: "midjourney imagenes" },
  { slug: "v0", label: "v0 (Vercel)", mono: true, keywords: "v0 vercel ui" },
  { slug: "groq", label: "Groq", mono: true, keywords: "groq inferencia" },
  { slug: "qwen-color", label: "Qwen", mono: false, keywords: "qwen alibaba ia" },
  { slug: "openrouter", label: "OpenRouter", mono: true, keywords: "openrouter api modelos" },
];

// ==================== 2. LOGOS OFICIALES DE APPS COMUNES (simple-icons) ====================
const SIMPLE_CDN = "https://cdn.simpleicons.org";

export const BRAND_APP_ICONS = [
  // Navegadores
  { slug: "brave", label: "Brave", category: "web", mono: false, keywords: "brave navegador browser" },
  { slug: "googlechrome", label: "Google Chrome", category: "web", mono: false, keywords: "chrome google navegador" },
  { slug: "firefoxbrowser", label: "Firefox", category: "web", mono: false, keywords: "firefox mozilla navegador" },
  { slug: "opera", label: "Opera", category: "web", mono: false, keywords: "opera gx navegador" },
  { slug: "arc", label: "Arc Browser", category: "web", mono: false, keywords: "arc navegador" },
  { slug: "vivaldi", label: "Vivaldi", category: "web", mono: false, keywords: "vivaldi navegador" },
  // Desarrollo
  { slug: "visualstudiocode", label: "VS Code", category: "dev", mono: false, keywords: "vscode code editor" },
  { slug: "github", label: "GitHub", category: "dev", mono: true, keywords: "github git repo" },
  { slug: "git", label: "Git", category: "dev", mono: false, keywords: "git control versiones" },
  { slug: "docker", label: "Docker", category: "dev", mono: false, keywords: "docker contenedores" },
  { slug: "rust", label: "Rust", category: "dev", mono: true, keywords: "rust cargo lenguaje" },
  { slug: "python", label: "Python", category: "dev", mono: false, keywords: "python codigo" },
  { slug: "nodedotjs", label: "Node.js", category: "dev", mono: false, keywords: "node javascript npm" },
  { slug: "postman", label: "Postman", category: "dev", mono: false, keywords: "postman api rest" },
  { slug: "warp", label: "Warp Terminal", category: "dev", mono: false, keywords: "warp terminal consola" },
  { slug: "windowsterminal", label: "Windows Terminal", category: "dev", mono: true, keywords: "terminal powershell cmd" },
  { slug: "jetbrains", label: "JetBrains", category: "dev", mono: true, keywords: "intellij pycharm webstorm" },
  // Comunicación y Web
  { slug: "discord", label: "Discord", category: "web", mono: false, keywords: "discord chat voz" },
  { slug: "whatsapp", label: "WhatsApp", category: "web", mono: false, keywords: "whatsapp mensajes" },
  { slug: "telegram", label: "Telegram", category: "web", mono: false, keywords: "telegram chat" },
  { slug: "slack", label: "Slack", category: "web", mono: false, keywords: "slack trabajo" },
  { slug: "gmail", label: "Gmail", category: "web", mono: false, keywords: "gmail correo email" },
  { slug: "googledrive", label: "Google Drive", category: "web", mono: false, keywords: "drive nube archivos" },
  { slug: "youtube", label: "YouTube", category: "media", mono: false, keywords: "youtube video" },
  { slug: "twitch", label: "Twitch", category: "media", mono: false, keywords: "twitch stream" },
  { slug: "x", label: "X / Twitter", category: "web", mono: true, keywords: "twitter x social" },
  // Media, Diseño, Gaming y Productividad
  { slug: "spotify", label: "Spotify", category: "media", mono: false, keywords: "spotify musica" },
  { slug: "notion", label: "Notion", category: "media", mono: true, keywords: "notion notas" },
  { slug: "obsidian", label: "Obsidian", category: "media", mono: false, keywords: "obsidian notas markdown" },
  { slug: "figma", label: "Figma", category: "media", mono: false, keywords: "figma diseno ui" },
  { slug: "canva", label: "Canva", category: "media", mono: false, keywords: "canva diseno" },
  { slug: "blender", label: "Blender", category: "media", mono: false, keywords: "blender 3d" },
  { slug: "obsstudio", label: "OBS Studio", category: "media", mono: true, keywords: "obs grabar stream" },
  { slug: "vlcmediaplayer", label: "VLC", category: "media", mono: false, keywords: "vlc video reproductor" },
  { slug: "steam", label: "Steam", category: "media", mono: true, keywords: "steam juegos gaming" },
  { slug: "dota2", label: "Dota 2", category: "media", mono: false, keywords: "dota dota2 juegos gaming steam" },
  { slug: "epicgames", label: "Epic Games", category: "media", mono: true, keywords: "epic juegos" },
  { slug: "tailscale", label: "Tailscale", category: "sistema", mono: true, keywords: "tailscale vpn red" },
];

// ==================== 3. HACKERNOON PIXEL ICON LIBRARY (CC BY 4.0) ====================
// Repositorio: https://github.com/hackernoon/pixel-icon-library
export const PIXEL_HN_ICONS = [
  { cls: "hn-home", label: "Inicio", keywords: "home inicio casa pixel" },
  { cls: "hn-folder", label: "Carpeta", keywords: "folder carpeta explorador pixel" },
  { cls: "hn-folder-open", label: "Carpeta abierta", keywords: "folder archivos pixel" },
  { cls: "hn-code", label: "Código", keywords: "code editor programacion pixel" },
  { cls: "hn-code-block", label: "Bloque código", keywords: "code terminal ide pixel" },
  { cls: "hn-github", label: "GitHub Pixel", keywords: "github git repo pixel" },
  { cls: "hn-discord", label: "Discord Pixel", keywords: "discord chat voz pixel" },
  { cls: "hn-youtube", label: "YouTube Pixel", keywords: "youtube video pixel" },
  { cls: "hn-twitch", label: "Twitch Pixel", keywords: "twitch stream pixel" },
  { cls: "hn-reddit", label: "Reddit Pixel", keywords: "reddit foro pixel" },
  { cls: "hn-x", label: "X Pixel", keywords: "twitter x social pixel" },
  { cls: "hn-linkedin", label: "LinkedIn Pixel", keywords: "linkedin trabajo pixel" },
  { cls: "hn-globe", label: "Web / Globo", keywords: "globe web navegador internet pixel" },
  { cls: "hn-envelope", label: "Correo", keywords: "mail correo email pixel" },
  { cls: "hn-comment-dots", label: "Chat / Mensajes", keywords: "chat mensajes pixel" },
  { cls: "hn-music", label: "Música", keywords: "music spotify audio pixel" },
  { cls: "hn-play", label: "Reproducir", keywords: "play video media pixel" },
  { cls: "hn-gaming", label: "Gaming", keywords: "game juegos steam pixel" },
  { cls: "hn-bolt", label: "Rayo / IA", keywords: "bolt rayo energia ia rapido pixel" },
  { cls: "hn-sparkles", label: "IA / Magia", keywords: "sparkles ia gemini claude codex pixel" },
  { cls: "hn-fire", label: "Fuego", keywords: "fire fuego tendencia pixel" },
  { cls: "hn-star", label: "Estrella", keywords: "star favorito estrella pixel" },
  { cls: "hn-heart", label: "Corazón", keywords: "heart favorito me gusta pixel" },
  { cls: "hn-cloud", label: "Nube", keywords: "cloud nube drive pixel" },
  { cls: "hn-download", label: "Descargas", keywords: "download descargas pixel" },
  { cls: "hn-upload", label: "Subir", keywords: "upload subir pixel" },
  { cls: "hn-cog", label: "Ajustes", keywords: "cog settings configuracion pixel" },
  { cls: "hn-lock", label: "Candado", keywords: "lock seguridad password pixel" },
  { cls: "hn-shield", label: "Escudo / VPN", keywords: "shield vpn seguridad pixel" },
  { cls: "hn-camera", label: "Cámara", keywords: "camera fotos captura pixel" },
  { cls: "hn-book-heart", label: "Notas / Libro", keywords: "book notas obsidian notion pixel" },
  { cls: "hn-calender", label: "Calendario", keywords: "calendar agenda pixel" },
  { cls: "hn-bell", label: "Alertas", keywords: "bell notificaciones pixel" },
  { cls: "hn-trophy", label: "Trofeo", keywords: "trophy logros pixel" },
  { cls: "hn-search", label: "Buscar", keywords: "search lupa buscar pixel" },
  { cls: "hn-trash", label: "Papelera", keywords: "trash basura papelera pixel" },
  { cls: "hn-user", label: "Usuario", keywords: "user perfil cuenta pixel" },
  { cls: "hn-sun", label: "Sol / Tema claro", keywords: "sun sol luz pixel" },
  { cls: "hn-moon", label: "Luna / Suspender", keywords: "moon luna noche pixel" },
  { cls: "hn-wrench", label: "Herramientas", keywords: "wrench herramientas utilidades pixel" },
];

// ==================== 4. PACK MODERNO OFFLINE (37 SVG INLINE) ====================
export const ICON_PACK = [
  {
    key: "codex",
    label: "Codex (OpenAI)",
    category: "ia",
    keywords: "codex openai ia code agent",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#10D7A0" fill-opacity="0.18" stroke="#10D7A0" stroke-width="1.6"/>
      <path d="M13 13L8.5 18L13 23" stroke="#10D7A0" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M23 13L27.5 18L23 23" stroke="#10D7A0" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M19.8 11.5L16.2 24.5" stroke="#A7F3D0" stroke-width="2.2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "claude",
    label: "Claude Code",
    category: "ia",
    keywords: "claude anthropic ia code",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#F59E48" fill-opacity="0.18" stroke="#F59E48" stroke-width="1.6"/>
      <g stroke="#F59E48" stroke-width="2.2" stroke-linecap="round">
        <line x1="18" y1="8.5" x2="18" y2="27.5"/>
        <line x1="8.5" y1="18" x2="27.5" y2="18"/>
        <line x1="11.3" y1="11.3" x2="24.7" y2="24.7"/>
        <line x1="24.7" y1="11.3" x2="11.3" y2="24.7"/>
      </g>
      <circle cx="18" cy="18" r="3.4" fill="#FDE68A"/>
    </svg>`,
  },
  {
    key: "gemini",
    label: "Google Gemini",
    category: "ia",
    keywords: "gemini google ia sparkle",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#60A5FA" fill-opacity="0.18" stroke="#818CF8" stroke-width="1.6"/>
      <path d="M18 7.5C18.9 13.7 22.3 17.1 28.5 18C22.3 18.9 18.9 22.3 18 28.5C17.1 22.3 13.7 18.9 7.5 18C13.7 17.1 17.1 13.7 18 7.5Z" fill="#93C5FD"/>
    </svg>`,
  },
  {
    key: "antigravity",
    label: "Antigravity (Google)",
    category: "ia",
    keywords: "antigravity agy google ide agente ia",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <defs>
        <linearGradient id="agyGrad" x1="6" y1="6" x2="30" y2="30" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#38BDF8"/>
          <stop offset="50%" stop-color="#6366F1"/>
          <stop offset="100%" stop-color="#C084FC"/>
        </linearGradient>
      </defs>
      <rect x="2" y="2" width="32" height="32" rx="10" fill="url(#agyGrad)" fill-opacity="0.18" stroke="url(#agyGrad)" stroke-width="1.6"/>
      <path d="M18 8.2L26.8 26.2C27.2 27 26.3 27.8 25.5 27.3L19.4 23.4C18.5 22.8 17.5 22.8 16.6 23.4L10.5 27.3C9.7 27.8 8.8 27 9.2 26.2L18 8.2Z" fill="url(#agyGrad)"/>
      <circle cx="18" cy="17.8" r="2.3" fill="#FFFFFF"/>
    </svg>`,
  },
  {
    key: "chatgpt",
    label: "ChatGPT / Bot",
    category: "ia",
    keywords: "chatgpt openai bot asistente",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#14B8A6" fill-opacity="0.18" stroke="#2DD4BF" stroke-width="1.6"/>
      <circle cx="18" cy="18" r="8.5" stroke="#5EEAD4" stroke-width="1.8" stroke-dasharray="4 3"/>
      <circle cx="18" cy="18" r="4" fill="#2DD4BF"/>
    </svg>`,
  },
  {
    key: "copilot",
    label: "Copilot / Agente",
    category: "ia",
    keywords: "copilot github robot ia",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#6366F1" fill-opacity="0.2" stroke="#818CF8" stroke-width="1.6"/>
      <rect x="8.5" y="12" width="19" height="13" rx="6" fill="#312E81" stroke="#A5B4FC" stroke-width="1.7"/>
      <circle cx="14.5" cy="18.5" r="2.1" fill="#38BDF8"/>
      <circle cx="21.5" cy="18.5" r="2.1" fill="#38BDF8"/>
      <path d="M18 8.5V12" stroke="#A5B4FC" stroke-width="1.8" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "local-ai",
    label: "IA Local / LLM",
    category: "ia",
    keywords: "lmstudio ollama local llm gpu chip",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#A855F7" fill-opacity="0.2" stroke="#C084FC" stroke-width="1.6"/>
      <rect x="11" y="11" width="14" height="14" rx="3.5" fill="#581C87" stroke="#E9D5FF" stroke-width="1.6"/>
      <path d="M15 7V11M21 7V11M15 25V29M21 25V29M7 15H11M7 21H11M25 15H29M25 21H29" stroke="#C084FC" stroke-width="1.7" stroke-linecap="round"/>
      <circle cx="18" cy="18" r="2.4" fill="#F0ABFC"/>
    </svg>`,
  },
  {
    key: "spark",
    label: "Chispa IA",
    category: "ia",
    keywords: "ai magia prompt automatizacion",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#EC4899" fill-opacity="0.18" stroke="#F472B6" stroke-width="1.6"/>
      <path d="M19.5 7L10.5 19.5H17.5L16.5 29L25.5 16.5H18.5L19.5 7Z" fill="#F9A8D4" stroke="#F472B6" stroke-width="1.4" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "terminal",
    label: "Terminal / Shell",
    category: "dev",
    keywords: "terminal powershell cmd bash consola",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="5" width="30" height="26" rx="7" fill="#0F172A" stroke="#38BDF8" stroke-width="1.7"/>
      <path d="M10 14L15 18.5L10 23" stroke="#38BDF8" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>
      <line x1="18" y1="23" x2="26" y2="23" stroke="#94A3B8" stroke-width="2.3" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "code",
    label: "Editor / VS Code",
    category: "dev",
    keywords: "vscode cursor windsurf ide codigo",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#2563EB" fill-opacity="0.24" stroke="#60A5FA" stroke-width="1.7"/>
      <path d="M14 13L9 18L14 23M22 13L27 18L22 23" stroke="#93C5FD" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M19.5 11.5L16.5 24.5" stroke="#38BDF8" stroke-width="1.8" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "git",
    label: "Git / Control Versión",
    category: "dev",
    keywords: "git github gitlab branch commit",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#EA580C" fill-opacity="0.2" stroke="#FB923C" stroke-width="1.6"/>
      <circle cx="13" cy="11.5" r="2.6" stroke="#FDBA74" stroke-width="1.8"/>
      <circle cx="13" cy="24.5" r="2.6" stroke="#FDBA74" stroke-width="1.8"/>
      <circle cx="23.5" cy="16" r="2.6" stroke="#FDBA74" stroke-width="1.8"/>
      <path d="M13 14.2V21.8M15.6 12.6C18.5 13 20.5 14 21.4 15" stroke="#FB923C" stroke-width="2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "docker",
    label: "Contenedor / Docker",
    category: "dev",
    keywords: "docker container vm kube servidor",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#0284C7" fill-opacity="0.22" stroke="#38BDF8" stroke-width="1.6"/>
      <rect x="9" y="17" width="5" height="4.5" rx="1" fill="#7DD3FC"/>
      <rect x="15.5" y="17" width="5" height="4.5" rx="1" fill="#7DD3FC"/>
      <rect x="22" y="17" width="5" height="4.5" rx="1" fill="#7DD3FC"/>
      <rect x="15.5" y="11" width="5" height="4.5" rx="1" fill="#38BDF8"/>
      <path d="M8 23.5H28C27 26.5 23.5 28 18 28C12.5 28 9 26.5 8 23.5Z" fill="#0EA5E9"/>
    </svg>`,
  },
  {
    key: "database",
    label: "Base de Datos",
    category: "dev",
    keywords: "sql postgres sqlite mongodb db datos",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#0D9488" fill-opacity="0.2" stroke="#2DD4BF" stroke-width="1.6"/>
      <ellipse cx="18" cy="12" rx="8.5" ry="3.2" fill="#134E4A" stroke="#5EEAD4" stroke-width="1.7"/>
      <path d="M9.5 12V24C9.5 25.8 13.3 27.2 18 27.2C22.7 27.2 26.5 25.8 26.5 24V12" stroke="#5EEAD4" stroke-width="1.7"/>
      <path d="M9.5 18C9.5 19.8 13.3 21.2 18 21.2C22.7 21.2 26.5 19.8 26.5 18" stroke="#2DD4BF" stroke-width="1.5"/>
    </svg>`,
  },
  {
    key: "rust",
    label: "Rust / Compilador",
    category: "dev",
    keywords: "rust cargo binario compilador sistema",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#C2410C" fill-opacity="0.24" stroke="#FB923C" stroke-width="1.6"/>
      <circle cx="18" cy="18" r="8.2" stroke="#FDBA74" stroke-width="2" stroke-dasharray="3 2.5"/>
      <path d="M14.5 23V13H19.5C21.2 13 22.3 14 22.3 15.6C22.3 17 21.4 18 19.8 18.2L22.5 23M14.5 18.2H19.4" stroke="#FFF7ED" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "api",
    label: "API / Postman",
    category: "dev",
    keywords: "api rest http webhook server red",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#7C3AED" fill-opacity="0.22" stroke="#A78BFA" stroke-width="1.6"/>
      <circle cx="11" cy="18" r="2.6" fill="#C4B5FD"/>
      <circle cx="25" cy="12" r="2.6" fill="#38BDF8"/>
      <circle cx="25" cy="24" r="2.6" fill="#34D399"/>
      <path d="M13.5 17L22.5 13M13.5 19L22.5 23" stroke="#DDD6FE" stroke-width="1.8" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "dev-folder",
    label: "Proyectos / Repo",
    category: "dev",
    keywords: "proyectos carpeta workspace repo",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M4 11C4 9.34 5.34 8 7 8H14L17 11H29C30.66 11 32 12.34 32 14V26C32 27.66 30.66 29 29 29H7C5.34 29 4 27.66 4 26V11Z" fill="#3B82F6" fill-opacity="0.25" stroke="#60A5FA" stroke-width="1.7"/>
      <path d="M15 17L12 20L15 23M21 17L24 20L21 23" stroke="#BFDBFE" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "folder",
    label: "Carpeta / Explorador",
    category: "sistema",
    keywords: "carpeta explorador archivos explorer",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M4 11C4 9.34 5.34 8 7 8H14L17 11H29C30.66 11 32 12.34 32 14V26C32 27.66 30.66 29 29 29H7C5.34 29 4 27.66 4 26V11Z" fill="#F59E0B" fill-opacity="0.26" stroke="#FBBF24" stroke-width="1.8" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "downloads",
    label: "Descargas",
    category: "sistema",
    keywords: "descargas downloads flecha",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#059669" fill-opacity="0.22" stroke="#34D399" stroke-width="1.6"/>
      <path d="M18 9.5V22.5M18 22.5L13 17.5M18 22.5L23 17.5" stroke="#6EE7B7" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M10.5 26.5H25.5" stroke="#34D399" stroke-width="2.2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "documents",
    label: "Documentos",
    category: "sistema",
    keywords: "documentos archivos pdf texto word",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M10 6H21L27 12V28C27 29.1 26.1 30 25 30H10C8.9 30 8 29.1 8 28V8C8 6.9 8.9 6 10 6Z" fill="#3B82F6" fill-opacity="0.22" stroke="#93C5FD" stroke-width="1.7" stroke-linejoin="round"/>
      <path d="M21 6V12H27" stroke="#93C5FD" stroke-width="1.6"/>
      <path d="M12.5 18H22.5M12.5 22.5H19.5" stroke="#DBEAFE" stroke-width="1.8" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "settings",
    label: "Configuración",
    category: "sistema",
    keywords: "ajustes configuracion panel control",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#475569" fill-opacity="0.3" stroke="#94A3B8" stroke-width="1.6"/>
      <circle cx="18" cy="18" r="4.2" stroke="#E2E8F0" stroke-width="2"/>
      <path d="M18 9V11.5M18 24.5V27M9 18H11.5M24.5 18H27M11.6 11.6L13.4 13.4M22.6 22.6L24.4 24.4M24.4 11.6L22.6 13.4M13.4 22.6L11.6 24.4" stroke="#CBD5E1" stroke-width="2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "monitor",
    label: "Pantalla / PC",
    category: "sistema",
    keywords: "monitor pantalla escritorio pc sistema",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="5" y="7" width="26" height="17" rx="3.5" fill="#0F172A" stroke="#60A5FA" stroke-width="1.8"/>
      <path d="M14 29H22M18 24V29" stroke="#93C5FD" stroke-width="2" stroke-linecap="round"/>
      <path d="M9.5 18L13.5 14L17 17L21.5 12L26.5 16" stroke="#34D399" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "drive",
    label: "Disco / SSD",
    category: "sistema",
    keywords: "disco ssd usb almacenamiento unidad",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="5" y="11" width="26" height="14" rx="4" fill="#1E293B" stroke="#38BDF8" stroke-width="1.7"/>
      <circle cx="25" cy="18" r="2" fill="#34D399"/>
      <line x1="10" y1="18" x2="19" y2="18" stroke="#94A3B8" stroke-width="2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "shield",
    label: "Seguridad / VPN",
    category: "sistema",
    keywords: "seguridad vpn candado password antivirus",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M18 5.5L28 9.5V17.5C28 23.6 23.8 28.4 18 30.5C12.2 28.4 8 23.6 8 17.5V9.5L18 5.5Z" fill="#10B981" fill-opacity="0.22" stroke="#34D399" stroke-width="1.8" stroke-linejoin="round"/>
      <path d="M14 18L16.8 20.8L22.5 15" stroke="#A7F3D0" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "trash",
    label: "Papelera",
    category: "sistema",
    keywords: "papelera basura limpiar recycle",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#EF4444" fill-opacity="0.16" stroke="#F87171" stroke-width="1.5"/>
      <path d="M11 13H25M14.5 13V10.5H21.5V13M13 13L14 26H22L23 13" stroke="#FCA5A5" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "browser",
    label: "Navegador Web",
    category: "web",
    keywords: "chrome edge brave firefox internet web",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <circle cx="18" cy="18" r="13" fill="#0EA5E9" fill-opacity="0.2" stroke="#38BDF8" stroke-width="1.8"/>
      <ellipse cx="18" cy="18" rx="6" ry="13" stroke="#7DD3FC" stroke-width="1.5"/>
      <line x1="5" y1="18" x2="31" y2="18" stroke="#7DD3FC" stroke-width="1.5"/>
      <path d="M7.5 12H28.5M7.5 24H28.5" stroke="#38BDF8" stroke-width="1.3" stroke-opacity="0.7"/>
    </svg>`,
  },
  {
    key: "mail",
    label: "Correo / Gmail",
    category: "web",
    keywords: "correo email gmail outlook bandeja",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="4" y="8" width="28" height="20" rx="5" fill="#EF4444" fill-opacity="0.2" stroke="#F87171" stroke-width="1.7"/>
      <path d="M6.5 10.5L18 19.5L29.5 10.5" stroke="#FECACA" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "chat",
    label: "Mensajes / WhatsApp",
    category: "web",
    keywords: "chat mensajes whatsapp telegram slack",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M18 6C11.4 6 6 10.8 6 16.8C6 19.8 7.4 22.5 9.6 24.4L8.2 29.8L14 27.6C15.3 27.9 16.6 28.1 18 28.1C24.6 28.1 30 23.3 30 17.3C30 11.3 24.6 6 18 6Z" fill="#22C55E" fill-opacity="0.22" stroke="#4ADE80" stroke-width="1.7" stroke-linejoin="round"/>
      <circle cx="13.5" cy="17" r="1.5" fill="#BBF7D0"/>
      <circle cx="18" cy="17" r="1.5" fill="#BBF7D0"/>
      <circle cx="22.5" cy="17" r="1.5" fill="#BBF7D0"/>
    </svg>`,
  },
  {
    key: "discord",
    label: "Voz / Comunidad",
    category: "web",
    keywords: "discord voz audifonos comunidad",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#5865F2" fill-opacity="0.28" stroke="#818CF8" stroke-width="1.6"/>
      <path d="M9.5 21V17.5C9.5 12.8 13.3 9 18 9C22.7 9 26.5 12.8 26.5 17.5V21" stroke="#C7D2FE" stroke-width="2" stroke-linecap="round"/>
      <rect x="8.5" y="18.5" width="4.5" height="7" rx="2" fill="#818CF8"/>
      <rect x="23" y="18.5" width="4.5" height="7" rx="2" fill="#818CF8"/>
    </svg>`,
  },
  {
    key: "cloud",
    label: "Nube / Drive",
    category: "web",
    keywords: "nube drive onedrive dropbox sync",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M11 26H25.5C28.5 26 31 23.6 31 20.6C31 17.9 29 15.6 26.3 15.3C25.3 11.4 21.8 8.5 17.6 8.5C12.8 8.5 9 12.3 9 17.1C6.7 17.7 5 19.8 5 22.3C5 24.4 7.7 26 11 26Z" fill="#38BDF8" fill-opacity="0.22" stroke="#7DD3FC" stroke-width="1.8" stroke-linejoin="round"/>
    </svg>`,
  },
  {
    key: "calendar",
    label: "Calendario",
    category: "web",
    keywords: "calendario agenda citas eventos",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="5" y="8" width="26" height="22" rx="4.5" fill="#6366F1" fill-opacity="0.22" stroke="#818CF8" stroke-width="1.7"/>
      <path d="M5 14.5H31M12.5 5.5V10.5M23.5 5.5V10.5" stroke="#C7D2FE" stroke-width="1.9" stroke-linecap="round"/>
      <rect x="10.5" y="18.5" width="4.5" height="4.5" rx="1" fill="#38BDF8"/>
    </svg>`,
  },
  {
    key: "music",
    label: "Música / Spotify",
    category: "media",
    keywords: "musica spotify audio youtube music",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#10B981" fill-opacity="0.22" stroke="#34D399" stroke-width="1.6"/>
      <path d="M14.5 23V12.5L24.5 10.5V21" stroke="#A7F3D0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="12" cy="23.5" r="2.7" fill="#34D399"/>
      <circle cx="22" cy="21.5" r="2.7" fill="#34D399"/>
    </svg>`,
  },
  {
    key: "video",
    label: "Video / YouTube",
    category: "media",
    keywords: "video youtube vlc peliculas streaming",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="6" width="30" height="24" rx="7" fill="#E11D48" fill-opacity="0.24" stroke="#FB7185" stroke-width="1.7"/>
      <path d="M15 13L23.5 18L15 23V13Z" fill="#FFE4E6"/>
    </svg>`,
  },
  {
    key: "notes",
    label: "Notas / Notion",
    category: "media",
    keywords: "notas obsidian notion bloc texto",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="6" y="4" width="24" height="28" rx="5" fill="#F59E0B" fill-opacity="0.2" stroke="#FBBF24" stroke-width="1.7"/>
      <path d="M11.5 12H24.5M11.5 17.5H24.5M11.5 23H19" stroke="#FEF3C7" stroke-width="2" stroke-linecap="round"/>
    </svg>`,
  },
  {
    key: "design",
    label: "Diseño / Figma",
    category: "media",
    keywords: "diseño figma photoshop canva arte paleta",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#EC4899" fill-opacity="0.2" stroke="#F472B6" stroke-width="1.6"/>
      <circle cx="14" cy="14" r="3" fill="#F472B6"/>
      <circle cx="22" cy="14" r="3" fill="#60A5FA"/>
      <circle cx="14" cy="22" r="3" fill="#34D399"/>
      <circle cx="22" cy="22" r="3" fill="#FBBF24"/>
    </svg>`,
  },
  {
    key: "calc",
    label: "Calculadora",
    category: "media",
    keywords: "calculadora finanzas excel matematicas",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="7" y="4" width="22" height="28" rx="5" fill="#1E293B" stroke="#38BDF8" stroke-width="1.7"/>
      <rect x="11" y="8.5" width="14" height="5" rx="1.5" fill="#0EA5E9" fill-opacity="0.45"/>
      <circle cx="13" cy="18.5" r="1.6" fill="#CBD5E1"/>
      <circle cx="18" cy="18.5" r="1.6" fill="#CBD5E1"/>
      <circle cx="23" cy="18.5" r="1.6" fill="#F59E0B"/>
      <circle cx="13" cy="24" r="1.6" fill="#CBD5E1"/>
      <circle cx="18" cy="24" r="1.6" fill="#CBD5E1"/>
      <circle cx="23" cy="24" r="1.6" fill="#34D399"/>
    </svg>`,
  },
  {
    key: "game",
    label: "Juegos / Steam",
    category: "media",
    keywords: "juegos steam epic gaming control",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="3" y="3" width="30" height="30" rx="9" fill="#7C3AED" fill-opacity="0.24" stroke="#A78BFA" stroke-width="1.6"/>
      <path d="M11 18H16M13.5 15.5V20.5" stroke="#EDE9FE" stroke-width="2" stroke-linecap="round"/>
      <circle cx="22.5" cy="16.5" r="1.6" fill="#34D399"/>
      <circle cx="25.5" cy="19.5" r="1.6" fill="#F472B6"/>
    </svg>`,
  },
  {
    key: "camera",
    label: "Cámara / Capturas",
    category: "media",
    keywords: "camara fotos capturas obs grabacion",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <path d="M6 13C6 11.3 7.3 10 9 10H12.5L14.5 7.5H21.5L23.5 10H27C28.7 10 30 11.3 30 13V25C30 26.7 28.7 28 27 28H9C7.3 28 6 26.7 6 25V13Z" fill="#0EA5E9" fill-opacity="0.22" stroke="#7DD3FC" stroke-width="1.7"/>
      <circle cx="18" cy="19" r="4.5" stroke="#E0F2FE" stroke-width="2"/>
    </svg>`,
  },
  {
    key: "custom",
    label: "Estrella / Favorito",
    category: "media",
    keywords: "favorito personalizado estrella acceso",
    svg: `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
      <rect x="2" y="2" width="32" height="32" rx="10" fill="#A855F7" fill-opacity="0.2" stroke="#C084FC" stroke-width="1.6"/>
      <path d="M18 8.5L20.8 14.5L27.4 15.3L22.5 19.9L23.8 26.5L18 23.2L12.2 26.5L13.5 19.9L8.6 15.3L15.2 14.5L18 8.5Z" fill="#E9D5FF" fill-opacity="0.85"/>
    </svg>`,
  },
];

const SVG_MAP = new Map(ICON_PACK.map((item) => [item.key, item.svg]));
const DASH_MAP = new Map(DASHBOARD_ICONS.map((item) => [item.slug, item]));
const LOBE_MAP = new Map(LOBE_AI_ICONS.map((item) => [item.slug, item]));
const BRAND_MAP = new Map(BRAND_APP_ICONS.map((item) => [item.slug, item]));
const PIXEL_MAP = new Map(PIXEL_HN_ICONS.map((item) => [item.cls, item]));

// Pack de iconos sincronizado localmente en %APPDATA%\GrowthDock\icon_packs\
// Contiene SOLO los iconos de los programas detectados en la PC del usuario (sin descargar todo el catálogo).
let localPackIcons = new Map();
let localPackAppNameIndex = new Map();

export function setLocalIconPackBundle(bundle) {
  localPackIcons = new Map();
  localPackAppNameIndex = new Map();
  if (!bundle || !bundle.icons || typeof bundle.icons !== "object") return;
  for (const [key, entry] of Object.entries(bundle.icons)) {
    if (!entry) continue;
    const normKey = String(key).toLowerCase();
    localPackIcons.set(normKey, entry);
    if (entry.dashSlug) {
      localPackIcons.set(String(entry.dashSlug).toLowerCase(), entry);
    }
    if (Array.isArray(entry.matchedApps)) {
      for (const appName of entry.matchedApps) {
        const clean = String(appName || "").trim().toLowerCase();
        if (clean) localPackAppNameIndex.set(clean, entry);
      }
    }
  }
}

export function hasLocalIconKey(slug) {
  if (!slug) return false;
  return localPackIcons.has(String(slug).toLowerCase().trim());
}

export function getLocalIconPackEntries() {
  const seen = new Set();
  const out = [];
  for (const entry of localPackIcons.values()) {
    if (!entry || seen.has(entry.key)) continue;
    seen.add(entry.key);
    out.push(entry);
  }
  out.sort((a, b) => a.key.localeCompare(b.key));
  return out;
}

export function formatDashboardSlugLabel(slug) {
  return String(slug || "")
    .split("-")
    .filter(Boolean)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");
}

export function getDashboardIconUrl(slug, variant = "color") {
  const clean = String(slug || "").toLowerCase().trim().replace(/\.svg$/i, "");
  const meta = DASH_MAP.get(clean);
  if (variant === "light" && meta?.light) {
    return `${DASHBOARD_CDN}/${encodeURIComponent(`${clean}-light`)}.svg`;
  }
  if (variant === "dark" && meta?.dark) {
    return `${DASHBOARD_CDN}/${encodeURIComponent(`${clean}-dark`)}.svg`;
  }
  return `${DASHBOARD_CDN}/${encodeURIComponent(clean)}.svg`;
}

export function getLobeIconUrl(slug) {
  return `${LOBE_CDN}/${encodeURIComponent(slug)}.svg`;
}

export function getSimpleIconUrl(slug, mono = false) {
  const clean = encodeURIComponent(slug.toLowerCase().trim());
  if (mono) {
    // En temas oscuros blanco limpio; en tema claro oscuro automáticamente vía clase .icon-mono-adaptive
    return `${SIMPLE_CDN}/${clean}/000000?viewbox=auto`;
  }
  return `${SIMPLE_CDN}/${clean}?viewbox=auto`;
}

export function getSimpleIconWhiteUrl(slug) {
  const clean = encodeURIComponent(slug.toLowerCase().trim());
  return `${SIMPLE_CDN}/${clean}/ffffff?viewbox=auto`;
}

export function getPresetSvg(key) {
  if (!key) return null;
  const clean = key.replace(/^svg:/, "").toLowerCase();
  if (clean === "claude-code") return SVG_MAP.get("claude") || null;
  return SVG_MAP.get(clean) || null;
}

export function getProviderSvg(provider) {
  const key = (provider || "custom").toLowerCase();
  if (key === "claude-code" || key === "claude") return SVG_MAP.get("claude");
  if (key === "codex" || key === "openai") return SVG_MAP.get("codex");
  if (key === "antigravity") return SVG_MAP.get("antigravity");
  if (key === "gemini" || key === "gemini-chat" || key === "google") return SVG_MAP.get("gemini");
  return SVG_MAP.get("custom");
}

function getSolidFolderSvg(color) {
  return `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
    <path d="M4.5 10.2C4.5 8.4 5.9 7 7.7 7H14.2L17.4 10.4H28.3C30.1 10.4 31.5 11.8 31.5 13.6V26.2C31.5 28 30.1 29.4 28.3 29.4H7.7C5.9 29.4 4.5 28 4.5 26.2V10.2Z" fill="${color}"/>
  </svg>`;
}

function getSolidAntigravitySvg(color) {
  return `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
    <path d="M18 6.5L28 27.2C28.4 28.1 27.4 28.9 26.5 28.4L19.6 24.1C18.6 23.5 17.4 23.5 16.4 24.1L9.5 28.4C8.6 28.9 7.6 28.1 8 27.2L18 6.5Z" fill="${color}"/>
  </svg>`;
}

function getSolidGlobeSvg(color) {
  return `<svg viewBox="0 0 36 36" fill="none" xmlns="http://www.w3.org/2000/svg">
    <circle cx="18" cy="18" r="12.5" stroke="${color}" stroke-width="2.4"/>
    <ellipse cx="18" cy="18" rx="6" ry="12.5" stroke="${color}" stroke-width="2.1"/>
    <path d="M6 18H30M8.2 12.2H27.8M8.2 23.8H27.8" stroke="${color}" stroke-width="2"/>
  </svg>`;
}

/**
 * Resuelve cualquier token guardado en `item.icon`:
 * - `dash:<slug>` -> Icono de dashboardicons.com (prioriza caché local en disco)
 * - `lobe:<slug>` -> Logo oficial de IA (lobehub/lobe-icons)
 * - `brand:<slug>` -> Logo oficial de app (simple-icons)
 * - `hn:<class>` -> Icono Pixel Art (hackernoon/pixel-icon-library)
 * - `svg:<key>` -> SVG inline offline
 */
export function resolveIconToken(token) {
  if (!token) return null;

  if (token.startsWith("dash:")) {
    const slug = token.slice(5).toLowerCase().trim();
    const meta = DASH_MAP.get(slug);
    const local = localPackIcons.get(slug);
    if (local?.colorDataUrl) {
      return {
        type: "img",
        content: local.colorDataUrl,
        source: "dashboard-local",
        slug,
        label: meta
          ? `${meta.label} (Local · Dashboard Icons)`
          : `${formatDashboardSlugLabel(slug)} (Local · Dashboard Icons)`,
      };
    }
    return {
      type: "remote-svg",
      url: getDashboardIconUrl(slug, "color"),
      mono: false,
      source: "dashboard",
      slug,
      label: meta ? `${meta.label} (Dashboard Icons)` : `${formatDashboardSlugLabel(slug)} (Dashboard Icons)`,
    };
  }

  if (token.startsWith("lobe:")) {
    const slug = token.slice(5);
    const meta = LOBE_MAP.get(slug);
    return {
      type: "remote-svg",
      url: getLobeIconUrl(slug),
      mono: meta ? meta.mono : !slug.endsWith("-color"),
      source: "lobe",
      slug,
      label: meta ? meta.label : `IA: ${slug}`,
    };
  }

  if (token.startsWith("brand:")) {
    const slug = token.slice(6);
    const meta = BRAND_MAP.get(slug);
    const mono = meta ? meta.mono : false;
    return {
      type: "remote-svg",
      url: getSimpleIconUrl(slug, mono),
      mono,
      source: "brand",
      slug,
      label: meta ? meta.label : `App: ${slug}`,
    };
  }

  if (token.startsWith("hn:")) {
    const cls = token.slice(3);
    const meta = PIXEL_MAP.get(cls);
    return {
      type: "pixel-font",
      cls,
      source: "pixel",
      label: meta ? `Pixel: ${meta.label}` : `Pixel: ${cls}`,
    };
  }

  if (token.startsWith("svg:")) {
    const key = token.slice(4);
    const found = ICON_PACK.find((i) => i.key === key);
    return {
      type: "svg",
      content: getPresetSvg(token),
      source: "svg",
      label: found ? found.label : key,
    };
  }

  return null;
}

// ==================== MAPEO AUTOMÁTICO DE TEMAS DE ICONOS ====================
// Reglas alineadas con `CURATED_RULES` en `src-tauri/src/icon_packs.rs`
const APP_ICON_MATCHERS = [
  // IA & Agentes
  { key: "claude-ai", re: /\b(claude|anthropic)\b/i, dash: "claude-ai", simple: "anthropic", lobe: "claude-color", pixel: "hn-sparkles" },
  { key: "openai", re: /\b(chatgpt|openai|codex)\b/i, dash: "openai", simple: "openai", lobe: "openai", pixel: "hn-bolt" },
  { key: "google-gemini", re: /\b(gemini|aistudio)\b/i, dash: "google-gemini", simple: "googlegemini", lobe: "gemini-color", pixel: "hn-sparkles" },
  { key: "antigravity", re: /\b(antigravity|agy)\b/i, dash: null, simple: null, lobe: "antigravity-color", builtinSvg: "antigravity", pixel: "hn-sparkles" },
  { key: "cursor", re: /\b(cursor)\b/i, dash: null, simple: "cursor", lobe: "cursor", pixel: "hn-code" },
  { key: "windsurf", re: /\b(windsurf|codeium)\b/i, dash: null, simple: "windsurf", lobe: "windsurf", pixel: "hn-code-block" },
  { key: "github-copilot", re: /\b(copilot)\b/i, dash: "github-copilot", simple: "githubcopilot", lobe: "githubcopilot", pixel: "hn-sparkles" },
  { key: "perplexity", re: /\b(perplexity)\b/i, dash: "perplexity", simple: "perplexity", lobe: "perplexity-color", pixel: "hn-search" },
  { key: "deepseek", re: /\b(deepseek)\b/i, dash: "deepseek", simple: "deepseek", lobe: "deepseek-color", pixel: "hn-sparkles" },
  { key: "ollama", re: /\b(ollama)\b/i, dash: "ollama", simple: "ollama", lobe: "ollama", pixel: "hn-bolt" },
  { key: "lmstudio", re: /\b(lm\s*studio|lmstudio)\b/i, dash: null, simple: null, lobe: "lmstudio", pixel: "hn-bolt" },
  { key: "grok", re: /\b(grok|xai)\b/i, dash: "grok", simple: "x", lobe: "grok", pixel: "hn-bolt" },
  { key: "n8n", re: /\b(n8n)\b/i, dash: "n8n", simple: "n8n", pixel: "hn-bolt" },
  // Navegadores
  { key: "brave", re: /\b(brave)\b/i, dash: "brave", simple: "brave", pixel: "hn-globe" },
  { key: "google-chrome", re: /\b(chrome|chromium)\b/i, dash: "google-chrome", simple: "googlechrome", pixel: "hn-globe" },
  { key: "firefox", re: /\b(firefox|zen\s*browser|waterfox|librewolf)\b/i, dash: "firefox", simple: "firefoxbrowser", pixel: "hn-globe" },
  { key: "microsoft-edge", re: /\b(msedge|microsoft\s*edge|edge)\b/i, dash: "microsoft-edge", simple: "microsoftedge", pixel: "hn-globe" },
  { key: "opera", re: /\b(opera)\b/i, dash: "opera", simple: "opera", pixel: "hn-globe" },
  { key: "vivaldi", re: /\b(vivaldi)\b/i, dash: "vivaldi", simple: "vivaldi", pixel: "hn-globe" },
  { key: "arc", re: /\b(arc\s*browser|arc\.exe)\b/i, dash: null, simple: "arc", pixel: "hn-globe" },
  // Desarrollo & Terminales
  { key: "visual-studio-code", re: /\b(vs\s*code|vscode|visual\s*studio\s*code|code\.exe)\b|^code$/i, dash: "visual-studio-code", simple: "visualstudiocode", pixel: "hn-code" },
  { key: "terminal", re: /\b(windows\s*terminal|wt\.exe|terminal|cmd\.exe|conemu|wezterm)\b|^wt$/i, dash: "terminal", simple: "windowsterminal", pixel: "hn-code-block" },
  { key: "powershell", re: /\b(powershell|pwsh)\b/i, dash: "powershell", simple: "powershell", pixel: "hn-code-block" },
  { key: "alacritty", re: /\b(alacritty)\b/i, dash: "alacritty", simple: "alacritty", pixel: "hn-code-block" },
  { key: "warp", re: /\b(warp)\b/i, dash: "terminal", simple: "warp", pixel: "hn-code-block" },
  { key: "github", re: /\b(github)\b/i, dash: "github", simple: "github", pixel: "hn-github" },
  { key: "git", re: /\b(git\s*bash|git\s*gui|gitkraken|sourcetree)\b/i, dash: "git", simple: "git", pixel: "hn-code" },
  { key: "docker", re: /\b(docker)\b/i, dash: "docker", simple: "docker", pixel: "hn-cog" },
  { key: "postman", re: /\b(postman)\b/i, dash: "postman", simple: "postman", pixel: "hn-bolt" },
  { key: "intellij", re: /\b(intellij|idea64)\b/i, dash: "intellij", simple: "intellijidea", pixel: "hn-code" },
  { key: "jetbrains-toolbox", re: /\b(jetbrains|pycharm|webstorm|rider|goland|clion|datagrip|phpstorm|android\s*studio)\b/i, dash: "jetbrains-toolbox", simple: "jetbrains", pixel: "hn-code" },
  { key: "neovim", re: /\b(neovim|nvim|vim)\b/i, dash: "neovim", simple: "neovim", pixel: "hn-code" },
  { key: "sublime-merge", re: /\b(sublime)\b/i, dash: "sublime-merge", simple: "sublimetext", pixel: "hn-code" },
  { key: "python", re: /\b(python|py\.exe|idle)\b/i, dash: "python", simple: "python", pixel: "hn-code" },
  { key: "rust", re: /\b(rust|rustup|cargo)\b/i, dash: "rust", simple: "rust", pixel: "hn-code" },
  { key: "nodejs", re: /\b(node\.js|nodejs)\b/i, dash: "nodejs", simple: "nodedotjs", pixel: "hn-code" },
  { key: "pgadmin", re: /\b(pgadmin|postgres|dbeaver)\b/i, dash: "pgadmin", simple: "postgresql", pixel: "hn-code" },
  { key: "cloudflare", re: /\b(cloudflare)\b/i, dash: "cloudflare", simple: "cloudflare", pixel: "hn-cloud" },
  { key: "vercel", re: /\b(vercel)\b/i, dash: "vercel", simple: "vercel", pixel: "hn-bolt" },
  { key: "supabase", re: /\b(supabase)\b/i, dash: "supabase", simple: "supabase", pixel: "hn-bolt" },
  { key: "linear", re: /\b(linear)\b/i, dash: "linear", simple: "linear", pixel: "hn-star" },
  { key: "jira", re: /\b(jira)\b/i, dash: "jira", simple: "jira", pixel: "hn-star" },
  // Comunicación & Web
  { key: "discord", re: /\b(discord)\b/i, dash: "discord", simple: "discord", pixel: "hn-discord" },
  { key: "whatsapp", re: /\b(whatsapp)\b/i, dash: "whatsapp", simple: "whatsapp", pixel: "hn-comment-dots" },
  { key: "telegram", re: /\b(telegram)\b/i, dash: "telegram", simple: "telegram", pixel: "hn-comment-dots" },
  { key: "slack", re: /\b(slack)\b/i, dash: "slack", simple: "slack", pixel: "hn-comment-dots" },
  { key: "microsoft-teams", re: /\b(microsoft\s*teams|ms-teams|teams)\b/i, dash: "microsoft-teams", simple: "microsoftteams", pixel: "hn-comment-dots" },
  { key: "zoom", re: /\b(zoom)\b/i, dash: "zoom", simple: "zoom", pixel: "hn-camera" },
  { key: "signal", re: /\b(signal)\b/i, dash: "signal", simple: "signal", pixel: "hn-comment-dots" },
  { key: "facebook-messenger", re: /\b(messenger)\b/i, dash: "facebook-messenger", simple: "messenger", pixel: "hn-comment-dots" },
  { key: "gmail", re: /\b(gmail)\b/i, dash: "gmail", simple: "gmail", pixel: "hn-envelope" },
  { key: "microsoft-outlook", re: /\b(outlook|thunderbird)\b/i, dash: "microsoft-outlook", simple: "microsoftoutlook", pixel: "hn-envelope" },
  { key: "google-drive", re: /\b(google\s*drive|gdrive)\b/i, dash: "google-drive", simple: "googledrive", pixel: "hn-cloud" },
  { key: "google-calendar", re: /\b(google\s*calendar)\b/i, dash: "google-calendar", simple: "googlecalendar", pixel: "hn-calender" },
  { key: "google-meet", re: /\b(google\s*meet)\b/i, dash: "google-meet", simple: "googlemeet", pixel: "hn-camera" },
  { key: "reddit", re: /\b(reddit)\b/i, dash: "reddit", simple: "reddit", pixel: "hn-reddit" },
  { key: "x", re: /\b(twitter|x\.com)\b/i, dash: "x", simple: "x", pixel: "hn-x" },
  { key: "instagram", re: /\b(instagram)\b/i, dash: "instagram", simple: "instagram", pixel: "hn-camera" },
  { key: "facebook", re: /\b(facebook)\b/i, dash: "facebook", simple: "facebook", pixel: "hn-globe" },
  { key: "linkedin", re: /\b(linkedin)\b/i, dash: "linkedin", simple: "linkedin", pixel: "hn-linkedin" },
  // Media, Diseño, Gaming y Productividad
  { key: "youtube-music", re: /\b(youtube\s*music)\b/i, dash: "youtube-music", simple: "youtubemusic", pixel: "hn-music" },
  { key: "youtube", re: /\b(youtube)\b/i, dash: "youtube", simple: "youtube", pixel: "hn-youtube" },
  { key: "spotify", re: /\b(spotify)\b/i, dash: "spotify", simple: "spotify", pixel: "hn-music" },
  { key: "twitch", re: /\b(twitch)\b/i, dash: "twitch", simple: "twitch", pixel: "hn-twitch" },
  { key: "netflix", re: /\b(netflix)\b/i, dash: "netflix", simple: "netflix", pixel: "hn-play" },
  { key: "prime-video", re: /\b(prime\s*video)\b/i, dash: "prime-video", simple: "primevideo", pixel: "hn-play" },
  { key: "notion", re: /\b(notion)\b/i, dash: "notion", simple: "notion", pixel: "hn-book-heart" },
  { key: "obsidian", re: /\b(obsidian)\b/i, dash: "obsidian", simple: "obsidian", pixel: "hn-book-heart" },
  { key: "figma", re: /\b(figma)\b/i, dash: "figma", simple: "figma", pixel: "hn-star" },
  { key: "canva", re: /\b(canva)\b/i, dash: null, simple: "canva", pixel: "hn-star" },
  { key: "blender", re: /\b(blender)\b/i, dash: "blender", simple: "blender", pixel: "hn-fire" },
  { key: "obs-studio", re: /\b(obs\s*studio|obs64|obs32)\b/i, dash: null, simple: "obsstudio", pixel: "hn-camera" },
  { key: "vlc", re: /\b(vlc)\b/i, dash: "video", simple: "vlcmediaplayer", pixel: "hn-play" },
  { key: "adobe", re: /\b(photoshop|premiere|illustrator|after\s*effects|lightroom|acrobat|adobe)\b/i, dash: "adobe", simple: "adobe", pixel: "hn-camera" },
  { key: "microsoft-word", re: /\b(microsoft\s*word|winword|word)\b/i, dash: "microsoft-word", simple: "microsoftword", pixel: "hn-book-heart" },
  { key: "microsoft-excel", re: /\b(microsoft\s*excel|excel)\b/i, dash: "microsoft-excel", simple: "microsoftexcel", pixel: "hn-book-heart" },
  { key: "microsoft-powerpoint", re: /\b(powerpoint|powerpnt)\b/i, dash: "microsoft-powerpoint", simple: "microsoftpowerpoint", pixel: "hn-play" },
  { key: "atlassian-trello", re: /\b(trello)\b/i, dash: "atlassian-trello", simple: "trello", pixel: "hn-book-heart" },
  { key: "miro", re: /\b(miro)\b/i, dash: "miro", simple: "miro", pixel: "hn-star" },
  { key: "evernote", re: /\b(evernote)\b/i, dash: "evernote", simple: "evernote", pixel: "hn-book-heart" },
  // Juegos específicos SIEMPRE antes de launchers (Steam / Epic / Riot / Xbox)
  { key: "dota-2", re: /\b(dota\s*2|dota2|dota)\b/i, dash: "dota-2-icon", simple: "dota2", pixel: "hn-gaming" },
  { key: "valorant", re: /\b(valorant)\b/i, dash: null, simple: "valorant", pixel: "hn-gaming" },
  { key: "league-of-legends", re: /\b(league\s*of\s*legends)\b/i, dash: null, simple: "leagueoflegends", pixel: "hn-gaming" },
  { key: "minecraft", re: /\b(minecraft)\b/i, dash: "minecraft", simple: null, pixel: "hn-gaming" },
  { key: "roblox", re: /\b(roblox)\b/i, dash: null, simple: "roblox", pixel: "hn-gaming" },
  { key: "steam", re: /\b(steam)\b/i, dash: "steam", simple: "steam", pixel: "hn-gaming" },
  { key: "epic-games", re: /\b(epic\s*games|epicgameslauncher)\b/i, dash: "epic-games", simple: "epicgames", pixel: "hn-gaming" },
  { key: "riot-games", re: /\b(riot\s*client|riot\s*games)\b/i, dash: null, simple: "riotgames", pixel: "hn-gaming" },
  { key: "xbox-game-pass", re: /\b(xbox|battle\.net|ea\s*app|ubisoft)\b/i, dash: "xbox-game-pass", simple: "xbox", pixel: "hn-gaming" },
  { key: "plex", re: /\b(plex)\b/i, dash: "plex", simple: "plex", pixel: "hn-play" },
  { key: "jellyfin", re: /\b(jellyfin)\b/i, dash: "jellyfin", simple: "jellyfin", pixel: "hn-play" },
  // Sistema y Utilidades
  { key: "windows-explorer", re: /\b(explorer\.exe|explorador|file\s*explorer)\b|^explorer$/i, dash: "windows-explorer", simple: "files", pixel: "hn-folder" },
  { key: "microsoft-onedrive", re: /\b(onedrive)\b/i, dash: "microsoft-onedrive", simple: "microsoftonedrive", pixel: "hn-cloud" },
  { key: "dropbox", re: /\b(dropbox)\b/i, dash: "dropbox", simple: "dropbox", pixel: "hn-cloud" },
  { key: "tailscale", re: /\b(tailscale)\b/i, dash: "tailscale", simple: "tailscale", pixel: "hn-shield" },
  { key: "bitwarden", re: /\b(bitwarden)\b/i, dash: "bitwarden", simple: "bitwarden", pixel: "hn-lock" },
  { key: "1password", re: /\b(1password)\b/i, dash: "1password", simple: "1password", pixel: "hn-lock" },
  { key: "keepassxc", re: /\b(keepass)\b/i, dash: "keepassxc", simple: "keepassxc", pixel: "hn-lock" },
  { key: "7zip", re: /\b(7-?zip|7zfm|winrar)\b/i, dash: "7zip", simple: "7zip", pixel: "hn-folder" },
  { key: "anydesk", re: /\b(anydesk)\b/i, dash: "anydesk", simple: "anydesk", pixel: "hn-globe" },
  { key: "rustdesk", re: /\b(rustdesk)\b/i, dash: "rustdesk", simple: "rustdesk", pixel: "hn-globe" },
  { key: "nordvpn", re: /\b(nordvpn)\b/i, dash: "nordvpn", simple: "nordvpn", pixel: "hn-shield" },
  { key: "proton-vpn", re: /\b(proton\s*vpn|protonvpn)\b/i, dash: "proton-vpn", simple: "protonvpn", pixel: "hn-shield" },
  { key: "qbittorrent", re: /\b(qbittorrent|utorrent|bittorrent)\b/i, dash: "qbittorrent", simple: "qbittorrent", pixel: "hn-download" },
  { key: "nvidia", re: /\b(nvidia|geforce)\b/i, dash: "nvidia", simple: "nvidia", pixel: "hn-bolt" },
  { key: "amd", re: /\b(amd\s*software|radeon)\b/i, dash: "amd", simple: "amd", pixel: "hn-bolt" },
  { key: "logitech", re: /\b(logitech|lghub)\b/i, dash: "logitech", simple: "logitech", pixel: "hn-cog" },
  { key: "windows-11", re: /\b(taskmgr|administrador\s*de\s*tareas|configuraci[oó]n|settings|panel\s*de\s*control)\b/i, dash: "windows-11", simple: "windows11", pixel: "hn-cog" },
  { key: "folder", re: /\b(descargas|downloads)\b/i, dash: "folder", simple: null, pixel: "hn-download" },
  { key: "trash", re: /\b(papelera|recycle|trash)\b/i, dash: null, simple: null, pixel: "hn-trash" },
];

const GENERIC_PARENT_DIRS = new Set([
  "",
  "bin",
  "win64",
  "win32",
  "x64",
  "x86",
  "app",
  "apps",
  "game",
  "games",
  "steam",
  "programs",
  "desktop",
  "onedrive",
  "dropbox",
  "system32",
  "syswow64",
  "windows",
  "program files",
  "program files (x86)",
  "local",
  "roaming",
  "appdata",
  "users",
  "common",
  "start menu",
  "microsoft",
  "google",
]);

function extractAppSignals(item) {
  const primaryParts = [];
  if (item?.name) primaryParts.push(String(item.name));
  if (item?.icon) {
    const cleanTok = String(item.icon).replace(/^(dash|lobe|brand|hn|svg):/, "");
    primaryParts.push(cleanTok);
  }
  let stem = "";
  let folderHint = "";
  if (item?.target) {
    const t = String(item.target);
    const segments = t.split(/[\\/]/).filter(Boolean);
    const file = segments[segments.length - 1] || "";
    if (file) primaryParts.push(file);
    stem = file.replace(/\.(exe|lnk|bat|cmd|msc|url)$/i, "");
    if (stem) primaryParts.push(stem);
    if (segments.length >= 2) {
      const parent = segments[segments.length - 2].trim().toLowerCase();
      if (!GENERIC_PARENT_DIRS.has(parent)) {
        folderHint = parent;
      }
    }
  }
  const primaryHaystack = primaryParts.join(" ");
  const slugCandidates = [];
  const addSlugCand = (raw) => {
    const s = String(raw || "")
      .toLowerCase()
      .trim()
      .replace(/\.exe$/i, "")
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-+|-+$/g, "");
    if (s.length >= 2 && !slugCandidates.includes(s)) slugCandidates.push(s);
    const first = s.split("-")[0];
    if (first && first.length >= 4 && !slugCandidates.includes(first)) slugCandidates.push(first);
  };
  if (item?.icon?.startsWith("dash:")) addSlugCand(item.icon.slice(5));
  if (item?.name) addSlugCand(item.name);
  if (stem) addSlugCand(stem);
  return { primaryHaystack, folderHint, stem: stem.toLowerCase(), slugCandidates };
}

function findLocalIconForItem(item, matched, slugCandidates) {
  if (item?.kind === "folder") {
    return localPackIcons.get("folder") || null;
  }
  if (item?.icon?.startsWith("dash:")) {
    const k = item.icon.slice(5).toLowerCase().trim();
    if (localPackIcons.has(k)) return localPackIcons.get(k);
  }
  if (matched?.key && localPackIcons.has(matched.key)) {
    return localPackIcons.get(matched.key);
  }
  if (matched?.dash && localPackIcons.has(matched.dash)) {
    return localPackIcons.get(matched.dash);
  }
  const lowName = String(item?.name || "").trim().toLowerCase();
  if (lowName && localPackAppNameIndex.has(lowName)) {
    return localPackAppNameIndex.get(lowName);
  }
  for (const cand of slugCandidates) {
    if (localPackIcons.has(cand)) return localPackIcons.get(cand);
  }
  return null;
}

/**
 * Resuelve el icono correspondiente para cualquier elemento del Dock (fijado o ventana activa)
 * según el `iconTheme` seleccionado globalmente, priorizando los iconos descargados localmente
 * SOLO para los programas de esta PC.
 */
export function resolveThemedIconForApp(item, iconTheme = "original") {
  const rawTheme = (iconTheme || "original").toLowerCase();
  // Compatibilidad con alias antiguos
  const theme =
    rawTheme === "dashboard-icons"
      ? "dashboard-color"
      : rawTheme === "dashboard-mono" || rawTheme === "minimal-mono"
      ? "minimal-white"
      : rawTheme === "neon-glyph"
      ? "neon-glow"
      : rawTheme;

  if (theme === "original") return null;

  const { primaryHaystack, folderHint, stem, slugCandidates } = extractAppSignals(item);
  let matched = null;
  if (stem === "code" || stem === "code - insiders") {
    matched = APP_ICON_MATCHERS.find((m) => m.key === "visual-studio-code") || null;
  } else if (stem === "wt" || stem === "windowsterminal") {
    matched = APP_ICON_MATCHERS.find((m) => m.key === "terminal") || null;
  } else if (stem === "explorer") {
    matched = APP_ICON_MATCHERS.find((m) => m.key === "windows-explorer") || null;
  } else {
    matched = APP_ICON_MATCHERS.find((m) => m.re.test(primaryHaystack)) || null;
    if (!matched && folderHint) {
      matched = APP_ICON_MATCHERS.find((m) => m.re.test(folderHint)) || null;
    }
  }

  const localEntry = findLocalIconForItem(item, matched, slugCandidates);

  // 1) Dashboard Icons · Color o Neón Cyber Glow (prioriza SVG local cacheado)
  if (theme === "dashboard-color" || theme === "neon-glow") {
    if (localEntry?.colorDataUrl) {
      return {
        type: "img",
        content: localEntry.colorDataUrl,
        source: "local-pack",
        themed: true,
      };
    }
    if (item?.kind === "folder") {
      return {
        type: "remote-svg",
        url: getDashboardIconUrl("folder", "color"),
        mono: false,
        source: "dashboard",
        themed: true,
      };
    }
    if (matched?.dash) {
      return {
        type: "remote-svg",
        url: getDashboardIconUrl(matched.dash, "color"),
        mono: false,
        source: "dashboard",
        themed: true,
      };
    }
    if (matched?.lobe) {
      const meta = LOBE_MAP.get(matched.lobe);
      return {
        type: "remote-svg",
        url: getLobeIconUrl(matched.lobe),
        mono: meta ? meta.mono : !matched.lobe.endsWith("-color"),
        source: "lobe",
        themed: true,
      };
    }
    if (matched?.builtinSvg) {
      return {
        type: "svg",
        content: getPresetSvg(`svg:${matched.builtinSvg}`),
        source: "builtin",
        themed: true,
      };
    }
    if (matched?.simple) {
      return {
        type: "remote-svg",
        url: getSimpleIconUrl(matched.simple, false),
        mono: false,
        source: "brand",
        themed: true,
      };
    }
    return null;
  }

  // 2) Minimalista · Blanco sólido o Minimalista · Oscuro sólido
  if (theme === "minimal-white" || theme === "minimal-dark") {
    const isWhite = theme === "minimal-white";
    const solidHex = isWhite ? "#ffffff" : "#0f172a";

    if (item?.kind === "folder") {
      return { type: "svg", content: getSolidFolderSvg(solidHex), source: "solid", themed: true };
    }
    if (item?.kind === "url" && !matched && !localEntry) {
      return { type: "svg", content: getSolidGlobeSvg(solidHex), source: "solid", themed: true };
    }

    // Prioridad 1: silueta monocromática descargada localmente (Simple Icons / -light oficial / Lobe mono)
    if (localEntry?.monoDataUrl) {
      return {
        type: "img",
        content: localEntry.monoDataUrl,
        solidTone: isWhite
          ? localEntry.monoIsWhite
            ? "pure-white"
            : "force-white"
          : "force-dark",
        source: "local-pack",
        themed: true,
      };
    }

    // Prioridad 2: si aún no se sincronizó, silueta Simple Icons o LobeHub mono directa
    if (matched?.simple) {
      return {
        type: "remote-svg",
        url: getSimpleIconWhiteUrl(matched.simple),
        solidTone: isWhite ? "pure-white" : "force-dark",
        source: "brand",
        themed: true,
      };
    }
    if (matched?.lobe) {
      const baseLobe = matched.lobe.replace(/-color$/, "");
      return {
        type: "remote-svg",
        url: getLobeIconUrl(baseLobe),
        solidTone: isWhite ? "force-white" : "force-dark",
        source: "lobe",
        themed: true,
      };
    }
    if (matched?.key === "antigravity") {
      return { type: "svg", content: getSolidAntigravitySvg(solidHex), source: "solid", themed: true };
    }

    // Prioridad 3: variante color local estilizada a monocromo de alto contraste sin empastar
    if (localEntry?.colorDataUrl) {
      return {
        type: "img",
        content: localEntry.colorDataUrl,
        solidTone: isWhite ? "mono-soft-white" : "mono-soft-dark",
        source: "local-pack",
        themed: true,
      };
    }

    // Para apps desconocidas sin SVG en el pack, `dock.js` aplicará el filtro minimalista al icono nativo de Windows
    return null;
  }

  // 3) Pixel Art Retro (HackerNoon — 100% local offline)
  if (theme === "pixel-art") {
    if (item?.icon?.startsWith("hn:")) {
      return resolveIconToken(item.icon);
    }
    if (item?.kind === "folder") {
      return { type: "pixel-font", cls: "hn-folder", source: "pixel", themed: true };
    }
    if (item?.kind === "url") {
      return {
        type: "pixel-font",
        cls: matched?.pixel || "hn-globe",
        source: "pixel",
        themed: true,
      };
    }
    if (matched?.pixel) {
      return { type: "pixel-font", cls: matched.pixel, source: "pixel", themed: true };
    }
    return { type: "pixel-font", cls: "hn-star", source: "pixel", themed: true };
  }

  return null;
}
