// Puente IPC hacia Tauri v2 (window.__TAURI__) con fallback completo para vista previa en navegador

if (typeof window !== "undefined" && window.addEventListener) {
  const report = (line, promise) => {
    if (isTauriEnv()) invokeCmd("report_ui_error", {line, promise}).catch(() => {});
  };
  window.addEventListener("error", e => report(e.lineno || 0, false));
  window.addEventListener("unhandledrejection", () => report(0, true));
}

const STORAGE_KEY = "growthdock_preview_config_v1";

const mockRunningWindows = [
  {
    hwnd: 101,
    pid: 2201,
    title: "GrowthDock — Explorador de archivos",
    exePath: "C:\\Windows\\explorer.exe",
    exeName: "explorer.exe",
    isMinimized: false,
    isForeground: true,
  },
  {
    hwnd: 102,
    pid: 2201,
    title: "Descargas — Explorador de archivos",
    exePath: "C:\\Windows\\explorer.exe",
    exeName: "explorer.exe",
    isMinimized: true,
    isForeground: false,
  },
  {
    hwnd: 201,
    pid: 4410,
    title: "GrowthDock — Visual Studio Code",
    exePath: "C:\\Users\\User\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe",
    exeName: "Code.exe",
    isMinimized: false,
    isForeground: false,
  },
  {
    hwnd: 202,
    pid: 4410,
    title: "ai_monitor.rs — Visual Studio Code",
    exePath: "C:\\Users\\User\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe",
    exeName: "Code.exe",
    isMinimized: false,
    isForeground: false,
  },
  {
    hwnd: 203,
    pid: 4410,
    title: "Notas de arquitectura — Visual Studio Code",
    exePath: "C:\\Users\\User\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe",
    exeName: "Code.exe",
    isMinimized: true,
    isForeground: false,
  },
];

const mockInstalledApps = [
  { name: "Visual Studio Code", target: "C:\\Users\\User\\AppData\\Local\\Programs\\Microsoft VS Code\\Code.exe", source: "Usuario", category: "dev" },
  { name: "Cursor", target: "C:\\Users\\User\\AppData\\Local\\Programs\\cursor\\Cursor.exe", source: "Local", category: "dev" },
  { name: "Windsurf", target: "C:\\Users\\User\\AppData\\Local\\Programs\\Windsurf\\Windsurf.exe", source: "Local", category: "dev" },
  { name: "OpenAI Codex", target: "C:\\Users\\User\\AppData\\Local\\Programs\\OpenAI\\Codex\\Codex.exe", source: "Local", category: "ia" },
  { name: "LM Studio", target: "C:\\Users\\User\\AppData\\Local\\Programs\\LM Studio\\LM Studio.exe", source: "Local", category: "ia" },
  { name: "Google Chrome", target: "C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\Google Chrome.lnk", source: "Menú Inicio", category: "web" },
  { name: "Microsoft Edge", target: "C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\Microsoft Edge.lnk", source: "Menú Inicio", category: "web" },
  { name: "Discord", target: "C:\\Users\\User\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Discord Inc\\Discord.lnk", source: "Usuario", category: "web" },
  { name: "Spotify", target: "C:\\Users\\User\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Spotify.lnk", source: "Usuario", category: "media" },
  { name: "Notion", target: "C:\\Users\\User\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Notion.lnk", source: "Usuario", category: "media" },
  { name: "Steam", target: "C:\\ProgramData\\Microsoft\\Windows\\Start Menu\\Programs\\Steam\\Steam.lnk", source: "Menú Inicio", category: "media" },
  { name: "Warp Terminal", target: "C:\\Users\\User\\AppData\\Local\\Programs\\Warp\\warp.exe", source: "Local", category: "dev" },
  { name: "Calculadora", target: "C:\\Windows\\System32\\calc.exe", source: "Windows", category: "media" },
  { name: "Paint", target: "C:\\Windows\\System32\\mspaint.exe", source: "Windows", category: "media" },
  { name: "Administrador de tareas", target: "C:\\Windows\\System32\\Taskmgr.exe", source: "Windows", category: "sistema" },
  { name: "Configuración de Windows", target: "ms-settings:", source: "Windows", category: "sistema" },
];

// Solo para texto y atributos entre comillas de las plantillas HTML.
export function escapeHtml(value) {
  return String(value ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export function accentColor(value) {
  return /^#(?:[a-f\d]{3}|[a-f\d]{6})$/i.test(value) ? value : "#38bdf8";
}

// El tema de iconos tiene prioridad. Si conserva los iconos nativos,
// un tema visual minimalista también simplifica los indicadores.
export function resolveDockletTheme(theme, iconTheme, mode) {
  if (mode === "original") return "original";
  if (iconTheme && iconTheme !== "original") return iconTheme;
  return theme === "minimal-outline" || theme === "minimal-mono" ? "minimal-white" : "original";
}

export function isTauriEnv() {
  return Boolean(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
}

function defaultMockConfig() {
  const now = Date.now();
  return {
    settings: {
      position: "bottom",
      theme: "obsidian-glass",
      dockletTheme: "follow-icons",
      dockShortcut: "",
      dockMouseButton: "off",
      weatherLocation: "Lima",
      iconSize: 50,
      magnification: 1.62,
      magnificationRadius: 165,
      autoHide: false,
      outsideClickMode: "smart",
      autoHideDelayMs: 1200,
      alwaysOnTop: true,
      hideWindowsTaskbar: false,
      showReflections: true,
      showRunningApps: true,
      iconsLocked: false,
      windowGrouping: "stacked",
      showRunningBadge: true,
      showClockDocklet: true,
      showAiDocklet: true,
      aiDockletStyle: "compact-stack",
      showRamDocklet: true,
      showCpuDocklet: true,
      showGpuDocklet: true,
      showDiskDocklet: true,
      selectedDisks: ["C:"],
      showPowerPlanDocklet: true,
      opacity: 0.8,
      edgeOffsetPx: 12,
      aiPanelPinned: false,
    },
    items: [
      { id: "explorer", name: "Explorador", target: "C:\\Windows\\explorer.exe", kind: "app", icon: "svg:folder" },
      { id: "terminal", name: "Terminal", target: "powershell.exe", kind: "app", icon: "svg:terminal" },
      { id: "browser", name: "Navegador", target: "https://google.com", kind: "url", icon: "svg:browser" },
      { id: "sep-1", name: "Separador", target: "", kind: "separator" },
      { id: "app-codex", name: "Codex", target: "codex", kind: "app", icon: "lobe:openai" },
      { id: "app-claude", name: "Claude Code", target: "claude", kind: "app", icon: "lobe:claude-color" },
      { id: "app-gemini", name: "Gemini", target: "gemini", kind: "app", icon: "lobe:gemini-color" },
    ],
    subscriptions: [
      {
        id: "codex",
        provider: "codex",
        name: "OpenAI Codex",
        measurementSource: "local", measuredAt: new Date(now - 120000).toISOString(),
        planName: "ChatGPT Plus / Pro",
        accentColor: "#10d7a0",
        primaryWindow: {
          label: "Ventana 5 horas",
          used: 38,
          limit: 100,
          unit: "%",
          cycleHours: 5,
          nextResetAt: new Date(now + 3.2 * 3600 * 1000).toISOString(),
          autoReset: true,
          lastResetAt: null,
        },
        secondaryWindow: {
          label: "Límite Semanal",
          used: 44,
          limit: 100,
          unit: "%",
          cycleHours: 168,
          nextResetAt: new Date(now + 4.5 * 86400 * 1000).toISOString(),
          autoReset: true,
          lastResetAt: null,
        },
        autoTrackLocal: true,
        alertThresholdPct: 80,
        notes: "Sincroniza sesiones locales en ~/.codex",
        launchTarget: "powershell.exe",
      },
      {
        id: "claude-code",
        provider: "claude-code",
        measurementSource: "official", measuredAt: new Date(now - 180000).toISOString(),
        name: "Claude Code",
        planName: "Claude Pro / Max",
        accentColor: "#f59e48",
        primaryWindow: {
          label: "Sesión 5 horas",
          used: 68,
          limit: 100,
          unit: "%",
          cycleHours: 5,
          nextResetAt: new Date(now + 1.8 * 3600 * 1000).toISOString(),
          autoReset: true,
          lastResetAt: null,
        },
        secondaryWindow: {
          label: "Cuota Semanal",
          used: 52,
          limit: 100,
          unit: "%",
          cycleHours: 168,
          nextResetAt: new Date(now + 3.1 * 86400 * 1000).toISOString(),
          autoReset: true,
          lastResetAt: null,
        },
        autoTrackLocal: true,
        alertThresholdPct: 80,
        notes: "Lectura segura de ~/.claude/projects",
        launchTarget: "powershell.exe",
      },
      {
        id: "antigravity", provider: "antigravity", name: "Antigravity", planName: "Modelos Gemini",
        measurementSource: "official", measuredAt: new Date(now - 60000).toISOString(),
        accentColor: "#75adff", autoTrackLocal: true, enabled: true,
        primaryWindow: {label: "Sesión de 5 h", used: 24, limit:100, unit:"%", cycleHours: 5, autoReset:true, nextResetAt:new Date(now + 3600000).toISOString()},
      },
      {
        id:"gemini-chat", provider:"gemini-chat", name:"Gemini Chat", planName:"Cuenta personal",
        measurementSource: "", enabled:false, autoTrackLocal:true, accentColor:"#ad93fb",
        primaryWindow:{label:"Sesión de 5 h",used:0,limit:100,unit:"%",cycleHours:5,autoReset:false,nextResetAt:""},
      },
      {
        id:"gemini", provider:"gemini", name:"Gemini CLI", planName:"Solicitudes locales",
        measurementSource:"",enabled:false, autoTrackLocal:true,accentColor:"#69baff",
        primaryWindow:{label:"Últimas 24 h",used:0,limit:100,unit:"solicitudes",cycleHours:24,autoReset:false,nextResetAt:""},
      },
    ],
  };
}

function loadMock() {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) return JSON.parse(raw);
  } catch {
    // ignore
  }
  const cfg = defaultMockConfig();
  saveMock(cfg);
  return cfg;
}

function saveMock(cfg) {
  try {
    const settings = { ...cfg.settings, meteumApiKey: "" };
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ ...cfg, settings }));
  } catch {
    // ignore
  }
}

let mockPowerTimer = null;
const stoppedMockPids = new Set();
const mockBridges = new Set();
let mockClaudeBridgeInstalled = false;
let mockGeminiBridgeInstalled = false;
let mockPowerPlans = [
  { guid: "a1841308-3541-4fab-bc81-f71556f20b4a", name: "Economizador", active: false },
  { guid: "381b4222-f694-41f0-9685-ff5bb260df2e", name: "Equilibrado", active: true },
  { guid: "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", name: "Alto rendimiento", active: false },
];

// Un clic en una fila siempre activa esa sesión, incluso si el dock acaba de tomar el foco.
export function focusWindows(windows, toggle = false) {
  return invokeCmd("focus_window", {
    windows: windows.map((w) => ({ hwnd: w.hwnd, ownerPid: w.ownerPid ?? w.pid })),
    toggle: toggle && windows.length === 1,
  });
}

export async function invokeCmd(cmd, args = {}) {
  if (isTauriEnv()) {
    return window.__TAURI__.core.invoke(cmd, args);
  }

  // Fallback interactivo para pruebas en navegador sin Tauri
  const cfg = loadMock();
  switch (cmd) {
    case "get_app_config":
      return cfg;
    case "save_settings":
      cfg.settings = args.settings;
      if (args.aiProviders) for (const s of cfg.subscriptions) {
        const enabled = args.aiProviders.includes(s.provider);
        if (enabled && s.enabled === false) s.autoTrackLocal = true;
        s.enabled = enabled;
      }
      saveMock(cfg);
      return cfg;
    case "save_dock_items":
      cfg.items = args.items;
      saveMock(cfg);
      return cfg;
    case "get_subscriptions":
      return cfg.subscriptions;
    case "save_subscriptions":
      cfg.subscriptions = args.subscriptions;
      saveMock(cfg);
      return cfg.subscriptions;
    case "adjust_subscription_usage": {
      const sub = cfg.subscriptions.find((s) => s.id === args.subscriptionId);
      if (sub) {
        const w = args.windowSlot === "secondary" ? sub.secondaryWindow : sub.primaryWindow;
        if (w) {
          if (typeof args.exactValue === "number") {
            w.used = Math.max(0, Math.min(w.limit, args.exactValue));
          } else if (typeof args.delta === "number") {
            w.used = Math.max(0, Math.min(w.limit, w.used + args.delta));
          }
        }
        saveMock(cfg);
      }
      return cfg.subscriptions;
    }
    case "reset_subscription_window": {
      const sub = cfg.subscriptions.find((s) => s.id === args.subscriptionId);
      if (sub) {
        const w = args.windowSlot === "secondary" ? sub.secondaryWindow : sub.primaryWindow;
        if (w) {
          w.used = 0;
          w.lastResetAt = new Date().toISOString();
          w.nextResetAt = new Date(Date.now() + w.cycleHours * 3600 * 1000).toISOString();
        }
        saveMock(cfg);
      }
      return cfg.subscriptions;
    }
    case "sync_ai_now": {
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "toggle_ai_auto_sync": {
      const sub = cfg.subscriptions.find((s) => s.id === args.subscriptionId);
      if (sub) {
        sub.autoTrackLocal = Boolean(args.enabled);
        saveMock(cfg);
      }
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "install_claude_bridge": {
      mockClaudeBridgeInstalled = true;
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "uninstall_claude_bridge": {
      mockClaudeBridgeInstalled = false;
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "install_gemini_bridge": {
      mockGeminiBridgeInstalled = true;
      const item = cfg.subscriptions.find(s => s.provider === "gemini");
      item.measurementSource = "counter";
      item.primaryWindow.used = 31;
      saveMock(cfg);
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "uninstall_gemini_bridge": {
      mockGeminiBridgeInstalled = false;
      const telemetry = await invokeCmd("scan_local_ai_telemetry");
      return { subscriptions: cfg.subscriptions, telemetry };
    }
    case "configure_ai_integration":
      if (args.enabled) mockBridges.add(args.provider);
      else mockBridges.delete(args.provider);
      return invokeCmd("sync_ai_now");
    case "record_google_quota": {
      const sub = cfg.subscriptions.find(s => s.provider === args.provider);
      const windows = args.entries.map(e => ({used:e.used, limit:100, unit:"%", label:e.hours === 5 ? "Sesión de 5 h" : "Semanal",
        cycleHours:e.hours, nextResetAt:e.reset || "", autoReset:false}));
      [sub.primaryWindow, sub.secondaryWindow] = windows;
      sub.measurementSource = "manual";
      sub.measuredAt = new Date().toISOString();
      saveMock(cfg);
      return invokeCmd("sync_ai_now");
    }
    case "scan_local_ai_telemetry":
      return [
        {
          provider: "codex",
          detected: true,
          syncMode: "exact-server",
          bridgeInstalled: mockBridges.has("codex"),
          cliVersion: "0.169.0",
          detectedWindows: ["5h", "7d"],
          planDetected: "ChatGPT Plus",
          sessionsLast5h: 2,
          sessionsLast24h: 5,
          sessionsLast7d: 15,
          messagesLast5h: 26,
          messagesLast24h: 64,
          messagesLast7d: 180,
          tokensLast5h: 84200,
          tokensLast24h: 215000,
          tokensLast7d: 940000,
          lastActivityAt: new Date(Date.now() - 4 * 60000).toISOString(),
          sourceSummary: "Sincronizado directo de ~/.codex/sessions (cuota oficial)",
          syncedAt: new Date().toISOString(),
        },
        {
          provider: "claude-code",
          detected: true,
          syncMode: mockClaudeBridgeInstalled ? "exact-server" : "bridge-needed",
          bridgeInstalled: mockClaudeBridgeInstalled,
          cliVersion: "2.1.336",
          detectedWindows: mockClaudeBridgeInstalled ? ["7d"] : [],
          modelLatest: "Opus 5.5",
          sessionsLast5h: 3,
          sessionsLast24h: 7,
          sessionsLast7d: 24,
          messagesLast5h: 41,
          messagesLast24h: 98,
          messagesLast7d: 310,
          tokensLast5h: 142500,
          tokensLast24h: 390000,
          tokensLast7d: 1480000,
          lastActivityAt: new Date(Date.now() - 8 * 60000).toISOString(),
          sourceSummary: mockClaudeBridgeInstalled
            ? "Cuota oficial exacta vía statusLine de Claude Code (ventanas: 7d)"
            : "Activa el puente oficial statusLine para leer el % exacto de /usage",
          syncedAt: new Date().toISOString(),
        },
        {
          provider: "gemini",
          detected: true,
          syncMode: mockGeminiBridgeInstalled ? "cli-hook" : "bridge-needed",
          bridgeInstalled: mockGeminiBridgeInstalled,
          cliVersion: "0.64.0",
          detectedWindows: ["24h"],
          sessionsLast5h: 1,
          sessionsLast24h: 4,
          sessionsLast7d: 15,
          messagesLast5h: 12,
          messagesLast24h: 31,
          messagesLast7d: 95,
          tokensLast5h: 0,
          tokensLast24h: 0,
          tokensLast7d: 0,
          lastActivityAt: new Date(Date.now() - 28 * 60000).toISOString(),
          sourceSummary: mockGeminiBridgeInstalled
            ? "Hook Gemini CLI activo · 31 peticiones reales en 24h"
            : "Conecta el hook ligero de Gemini CLI",
          syncedAt: new Date().toISOString(),
        },
        { provider:"antigravity", detected:true, bridgeInstalled:mockBridges.has("antigravity"), syncMode:"exact-server" },
      ].filter((t) => cfg.subscriptions.some((s) => s.provider === t.provider && s.enabled !== false && s.autoTrackLocal !== false));
    case "list_installed_apps":
      return mockInstalledApps;
    case "get_running_windows":
      return mockRunningWindows;
    case "focus_window": {
      const group = args.windows
        .map(({ hwnd, ownerPid }) => mockRunningWindows.find((w) => w.hwnd === hwnd && w.pid === ownerPid))
        .filter(Boolean);
      if (!group.length) throw new Error("La sesión ya no está disponible en este escritorio.");
      const active = group.find((w) => w.isForeground);
      const sorted = [...group].sort((a, b) => a.hwnd - b.hwnd);
      const target = active
        ? sorted.find((w) => w.hwnd > active.hwnd) || sorted[0]
        : group[0];
      const minimize = args.toggle && active === target && !target.isMinimized;
      for (const w of mockRunningWindows) w.isForeground = !minimize && w === target;
      target.isMinimized = minimize;
      return null;
    }
    case "close_window": {
      const idx = mockRunningWindows.findIndex((w) => w.hwnd === args.hwnd);
      if (idx >= 0) mockRunningWindows.splice(idx, 1);
      return null;
    }
    case "get_system_metrics": {
      const jitter = (base, spread) =>
        Math.max(4, Math.min(96, Math.round(base + (Math.random() - 0.5) * spread)));
      const disks = [
        { drive: "C:", usedPct: 62, freeGb: 181.5, totalGb: 476.9 },
        { drive: "D:", usedPct: 48, freeGb: 484.2, totalGb: 931.5 },
        { drive: "E:", usedPct: 81, freeGb: 45.8, totalGb: 238.5 },
      ];
      return {
        memoryLoadPct: jitter(48, 4),
        usedGb: 15.4,
        totalGb: 32.0,
        cpuLoadPct: jitter(22, 12),
        gpuLoadPct: jitter(16, 10),
        gpuName: "GPU Vista Previa",
        diskLoadPct: disks[0].usedPct,
        diskFreeGb: disks[0].freeGb,
        diskTotalGb: disks[0].totalGb,
        diskDrive: disks[0].drive,
        disks,
      };
    }
    case "list_available_disks":
      return [
        { drive: "C:", usedPct: 62, freeGb: 181.5, totalGb: 476.9 },
        { drive: "D:", usedPct: 48, freeGb: 484.2, totalGb: 931.5 },
        { drive: "E:", usedPct: 81, freeGb: 45.8, totalGb: 238.5 },
      ];
    case "list_power_plans":
      return mockPowerPlans.map((p) => ({ ...p }));
    case "set_power_plan":
      mockPowerPlans = mockPowerPlans.map((p) => ({
        ...p,
        active: p.guid === args.guid,
      }));
      return mockPowerPlans.map((p) => ({ ...p }));
    case "set_taskbar_hidden":
      cfg.settings.hideWindowsTaskbar = Boolean(args.hide);
      saveMock(cfg);
      return cfg.settings.hideWindowsTaskbar;
    case "toggle_ai_monitor":
      window.open("ai-monitor.html", "_blank", "width=880,height=640");
      return true;
    case "set_ai_monitor_pinned":
      cfg.settings.aiPanelPinned = Boolean(args.pinned);
      saveMock(cfg);
      return cfg.settings.aiPanelPinned;
    case "run_power_action":
      return null;
    case "schedule_power_timer": {
      const mins = Math.max(1, Number(args.durationMinutes) || 30);
      mockPowerTimer = {
        active: true,
        action: args.action,
        durationMinutes: mins,
        repeat: Boolean(args.repeat),
        triggerAt: new Date(Date.now() + mins * 60 * 1000).toISOString(),
        remainingSeconds: mins * 60,
        label: args.label || `Temporizador (${mins}m)`,
      };
      return mockPowerTimer;
    }
    case "cancel_power_timer":
      mockPowerTimer = null;
      return { active: false, action: null, durationMinutes: 0, repeat: false, triggerAt: null, remainingSeconds: 0, label: "" };
    case "get_power_timer_status": {
      if (!mockPowerTimer) {
        return { active: false, action: null, durationMinutes: 0, repeat: false, triggerAt: null, remainingSeconds: 0, label: "" };
      }
      const rem = Math.max(0, Math.floor((Date.parse(mockPowerTimer.triggerAt) - Date.now()) / 1000));
      mockPowerTimer.remainingSeconds = rem;
      return { ...mockPowerTimer };
    }
    case "pick_path_dialog": {
      const isFolder = args.mode === "folder";
      const sample = isFolder
        ? "C:\\Users\\User\\Documents"
        : "C:\\Windows\\System32\\notepad.exe";
      const entered = window.prompt(
        isFolder
          ? "Vista previa navegador · Ingresa la ruta de la carpeta:"
          : "Vista previa navegador · Ingresa la ruta del archivo/app:",
        sample
      );
      return entered && entered.trim() ? entered.trim() : null;
    }
    case "desktop_icons":
      if (args.hidden != null) localStorage.setItem("previewHideDesktop", String(args.hidden));
      return localStorage.getItem("previewHideDesktop") === "true";
    case "set_diagnostics_enabled":
    case "get_diagnostic_logs":
    case "clear_diagnostic_logs": {
      if (cmd === "set_diagnostics_enabled") {
        localStorage.setItem("previewDiagnostics", String(args.enabled));
        if (args.enabled) localStorage.setItem("previewLog", "[INFO] [diagnostic] Registro activado");
      }
      if (cmd === "clear_diagnostic_logs") localStorage.setItem("previewLog", "");
      return {
        enabled: localStorage.getItem("previewDiagnostics") === "true",
        version: "0.1.4",
        taskbarSummary: "Vista previa del navegador · Sin conexión con Windows",
        entries: [localStorage.getItem("previewLog")].filter(Boolean),
      };
    }
    case "open_logs_folder":
      return null;
    case "get_weather":
      return {
        locationName: args.location || "Lima", provider: "Ejemplo local", tempC: 23, feelsLikeC: 24,
        humidityPct: 67, windKmh: 12, conditionCode: "partly-cloudy", conditionLabel: "Parcialmente nublado",
        isDay: true, fetchedAt: new Date().toISOString(),
      };
    case "stop_port_group": {
      const pids = new Set(args.endpoints.map(e => e.pid));
      for (const p of pids) stoppedMockPids.add(p);
      return pids.size;
    }
    case "list_dev_ports":
      return [
        [3000, 8010, 8010, "node.exe", "Next.js · GrowthDock", "Windsurf"],
        [3002, 8010, 8010, "node.exe", "Next.js · GrowthDock", "Windsurf"],
        [3001, 8012, 8010, "node.exe", "API local", "Windsurf"],
        [5173, 8005, 8005, "node.exe", "Vite · Portafolio", "VS Code"],
        [5432, 8015, 8015, "postgres.exe", null, null, "PostgreSQL"],
        [11005, 8111, 8111, "example.exe", null, null, "Servicio de ejemplo"],
      ].filter(([,pid]) => !stoppedMockPids.has(pid) && (args.includeAll || pid !== 8111))
       .map(([port, pid, groupPid, processName, commandHint, parentName, serviceName]) => ({
          port, pid, groupPid, processName, commandHint, parentName, serviceName, startedAt: String(pid),
          canStop: pid !== 8111, isDev: pid !== 8111, localAddr: "127.0.0.1", protocol: "TCP",
          url: "http://localhost:" + port,
       }));
    case "list_system_tray_items":
      return {
        networkOnline: true,
        apps: [["cloud", "Nube"], ["discord", "Discord"], ["docker", "Docker"],
          ["shield", "Protección"], ["mail", "Correo"], ["music", "Música"]]
          .map(([id, name], i) => ({id, name, tooltip: name, exePath: "preview:" + id, pid: 500 + i})),
      };
    case "extract_icon": {
      if (!args.path?.startsWith("preview:")) return null;
      const { getPresetSvg } = await import("./icons-svg.js");
      const svg = getPresetSvg(args.path.slice(8));
      return svg ? "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg) : null;
    }
    case "update_hit_rect":
    case "set_modal_overlay_mode":
    case "launch_dock_item":
    case "hide_ai_monitor":
      return null;
    default:
      return null;
  }
}

export async function listenEvent(eventName, handler) {
  if (isTauriEnv() && window.__TAURI__.event && window.__TAURI__.event.listen) {
    return window.__TAURI__.event.listen(eventName, (ev) => handler(ev.payload));
  }
  return () => {};
}

export function formatCountdown(isoString) {
  const target = Date.parse(isoString);
  if (Number.isNaN(target)) return "--:--";
  const diffSec = Math.max(0, Math.floor((target - Date.now()) / 1000));
  const days = Math.floor(diffSec / 86400);
  const hours = Math.floor((diffSec % 86400) / 3600);
  const mins = Math.floor((diffSec % 3600) / 60);
  const secs = diffSec % 60;

  const pad = (n) => String(n).padStart(2, "0");
  if (days > 0) {
    return `${days}d ${pad(hours)}h ${pad(mins)}m`;
  }
  return `${pad(hours)}:${pad(mins)}:${pad(secs)}`;
}

export function formatShortCountdown(isoString) {
  const target = Date.parse(isoString);
  if (Number.isNaN(target)) return "--";
  const diffSec = Math.max(0, Math.floor((target - Date.now()) / 1000));
  const days = Math.floor(diffSec / 86400);
  const hours = Math.floor((diffSec % 86400) / 3600);
  const mins = Math.floor((diffSec % 3600) / 60);
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${mins}m`;
  return `${mins}m`;
}

export function formatCompactNumber(n) {
  if (!n || n <= 0) return "0";
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}

export function calcPct(win) {
  if (!win || !win.limit || win.limit <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((win.used / win.limit) * 100)));
}
