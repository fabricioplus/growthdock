import { cancelMouseCapture } from "./mouse-capture.js";
import { openPreferences, setupPreferences, shortcutSettings, showSettingsError } from "./settings.js";
import {
  accentColor,
  calcPct,
  escapeHtml,
  focusWindows,
  resolveDockletTheme,
  formatShortCountdown,
  invokeCmd,
  listenEvent,
} from "./bridge.js";
import {
  BRAND_APP_ICONS,
  DASHBOARD_ICONS,
  formatDashboardSlugLabel,
  getDashboardIconUrl,
  getLocalIconPackEntries,
  getLobeIconUrl,
  getPresetSvg,
  getSimpleIconUrl,
  hasLocalIconKey,
  ICON_CATEGORIES,
  ICON_PACK,
  ICON_STYLE_TABS,
  LOBE_AI_ICONS,
  PIXEL_HN_ICONS,
  resolveIconToken,
  resolveThemedIconForApp,
  setLocalIconPackBundle,
} from "./icons-svg.js";

const state = {
  config: null,
  runningWindows: [],
  iconDataCache: new Map(),
  iconFailedAt: new Map(),
  hasMissingIcons: false,
  pointer: { active: false, x: 0, y: 0 },
  currentScales: new Map(),
  draggedItemId: null,
  modalOpen: false,
  contextMenuOpen: false,
  popover: {
    open: false,
    anchorEl: null,
    appName: "",
    windows: [],
    launchTarget: null,
    launchArgs: null,
    hideTimer: null,
  },
  iconPicker: {
    style: "dashboard",
    category: "all",
    query: "",
    selected: "",
  },
  localIconPack: null,
  iconPackSyncing: false,
  savedIconTheme: "original",
  installedApps: {
    list: [],
    loaded: false,
    loading: false,
    category: "all",
    query: "",
    activeTab: "installed",
  },
  powerTimer: {
    active: false,
    action: null,
    durationMinutes: 0,
    repeat: false,
    triggerAt: null,
    remainingSeconds: 0,
    label: "",
  },
  powerPlans: [],
  availableDisks: [],
  draftSelectedDisks: ["C:"],
  draftCyberNeonColor: "#22d3ee",
  weather: null,
  weatherLoading: false,
  weatherLastFetchedAt: 0,
  devPorts: [],
  devPortsIncludeAll: false,
  devPortsQuery: "",
  systemTray: { apps: [], networkOnline: true },
  lastTraySignature: "",
  trayPollCounter: 0,
  renderSeq: 0,
  lastWindowsSignature: "",
  adaptiveIconSize: 50,
  adaptiveMaxScale: 1.62,
  lastAiDockletSignature: "",
};

const els = {
  dockShell: document.getElementById("dock-shell"),
  pinnedItems: document.getElementById("pinned-items"),
  runningSep: document.getElementById("running-sep"),
  runningItems: document.getElementById("running-items"),
  aiSep: document.getElementById("ai-sep"),
  aiDocklet: document.getElementById("ai-docklet"),
  hwDocklet: document.getElementById("hw-docklet"),
  hwRam: document.getElementById("hw-ram"),
  hwCpu: document.getElementById("hw-cpu"),
  hwGpu: document.getElementById("hw-gpu"),
  hwDisks: document.getElementById("hw-disks"),
  ramVal: document.getElementById("ram-val"),
  ramBarFill: document.getElementById("ram-bar-fill"),
  cpuVal: document.getElementById("cpu-val"),
  cpuBarFill: document.getElementById("cpu-bar-fill"),
  gpuVal: document.getElementById("gpu-val"),
  gpuBarFill: document.getElementById("gpu-bar-fill"),
  diskSelectorRow: document.getElementById("disk-selector-row"),
  diskChipsList: document.getElementById("disk-chips-list"),
  powerPlanDocklet: document.getElementById("power-plan-docklet"),
  powerBatteryFill: document.getElementById("power-battery-fill"),
  powerPlanShort: document.getElementById("power-plan-short"),
  powerPlanTooltip: document.getElementById("power-plan-tooltip"),
  powerActivePlanBadge: document.getElementById("power-active-plan-badge"),
  powerPlansList: document.getElementById("power-plans-list"),
  weatherDocklet: document.getElementById("weather-docklet"),
  weatherIconSlot: document.getElementById("weather-icon-slot"),
  weatherTemp: document.getElementById("weather-temp"),
  weatherCity: document.getElementById("weather-city"),
  weatherConfigRow: document.getElementById("weather-config-row"),
  weatherTestResult: document.getElementById("weather-test-result"),
  weatherModal: document.getElementById("weather-modal"),
  weatherModalIcon: document.getElementById("weather-modal-icon"),
  weatherModalTemp: document.getElementById("weather-modal-temp"),
  weatherModalProvider: document.getElementById("weather-modal-provider"),
  weatherModalCity: document.getElementById("weather-modal-city"),
  weatherModalDesc: document.getElementById("weather-modal-desc"),
  weatherStatsGrid: document.getElementById("weather-stats-grid"),
  weatherStatFeels: document.getElementById("weather-stat-feels"),
  weatherStatHumidity: document.getElementById("weather-stat-humidity"),
  weatherStatWind: document.getElementById("weather-stat-wind"),
  weatherStatMinMax: document.getElementById("weather-stat-minmax"),
  weatherQuickForm: document.getElementById("weather-quick-form"),
  devPortsDocklet: document.getElementById("dev-ports-docklet"),
  devPortsPreview: document.getElementById("dev-ports-preview"),
  devPortsModal: document.getElementById("dev-ports-modal"),
  devPortsModalBadge: document.getElementById("dev-ports-modal-badge"),
  devPortsSearch: document.getElementById("dev-ports-search"),
  devPortsList: document.getElementById("dev-ports-list"),
  tabPortsDev: document.getElementById("tab-ports-dev"),
  tabPortsAll: document.getElementById("tab-ports-all"),
  systemTrayStrip: document.getElementById("system-tray-strip"),
  systemTrayApps: document.getElementById("system-tray-apps"),
  systemTraySep: document.getElementById("system-tray-sep"),
  trayNetBtn: document.getElementById("tray-net-btn"),
  trayVolBtn: document.getElementById("tray-vol-btn"),
  cyberNeonPaletteRow: document.getElementById("cyber-neon-palette-row"),
  cyberNeonSwatches: document.getElementById("cyber-neon-swatches"),
  cyberNeonPreviewPill: document.getElementById("cyber-neon-preview-pill"),
  setCyberNeonPicker: document.getElementById("set-cyber-neon-picker"),
  setCyberNeonHex: document.getElementById("set-cyber-neon-hex"),
  setIconTheme: document.getElementById("set-icon-theme"),
  setDockletTheme: document.getElementById("set-docklet-theme"),
  btnSyncIconPack: document.getElementById("btn-sync-icon-pack"),
  btnOpenIconPackDir: document.getElementById("btn-open-icon-pack-dir"),
  iconPackStatus: document.getElementById("icon-pack-status"),
  clockDocklet: document.getElementById("clock-docklet"),
  clockTime: document.getElementById("clock-time"),
  clockDate: document.getElementById("clock-date"),
  btnAddItem: document.getElementById("btn-add-item"),
  controlsDrawer: document.getElementById("controls-drawer"),
  controlsDrawerHandle: document.getElementById("controls-drawer-handle"),
  drawerTimerDot: document.getElementById("drawer-timer-dot"),
  drawerTooltip: document.getElementById("drawer-tooltip"),
  btnPower: document.getElementById("btn-power"),
  powerMiniCountdown: document.getElementById("power-mini-countdown"),
  powerTooltip: document.getElementById("power-tooltip"),
  btnToggleTaskbar: document.getElementById("btn-toggle-taskbar"),
  taskbarTooltip: document.getElementById("taskbar-tooltip"),
  btnSettings: document.getElementById("btn-settings"),
  sessionsPopover: document.getElementById("sessions-popover"),
  contextMenu: document.getElementById("context-menu"),
  settingsModal: document.getElementById("settings-modal"),
  settingsForm: document.getElementById("settings-form"),
  powerModal: document.getElementById("power-modal"),
  powerActiveBanner: document.getElementById("power-active-banner"),
  powerActiveTitle: document.getElementById("power-active-title"),
  powerActiveTime: document.getElementById("power-active-time"),
  powerTimerForm: document.getElementById("power-timer-form"),
  itemModal: document.getElementById("item-modal"),
  itemModalTabs: document.getElementById("item-modal-tabs"),
  tabInstalled: document.getElementById("tab-installed"),
  tabManual: document.getElementById("tab-manual"),
  installedCountBadge: document.getElementById("installed-count-badge"),
  installedPane: document.getElementById("installed-pane"),
  installedSearch: document.getElementById("installed-search"),
  btnRefreshInstalled: document.getElementById("btn-refresh-installed"),
  installedCatTabs: document.getElementById("installed-cat-tabs"),
  installedList: document.getElementById("installed-list"),
  itemForm: document.getElementById("item-form"),
  iconSelectedThumb: document.getElementById("icon-selected-thumb"),
  iconSelectedName: document.getElementById("icon-selected-name"),
  iconSearch: document.getElementById("icon-search"),
  iconStyleTabs: document.getElementById("icon-style-tabs"),
  iconCatTabs: document.getElementById("icon-cat-tabs"),
  iconPackGrid: document.getElementById("icon-pack-grid"),
  diagTaskbarStatus: document.getElementById("diag-taskbar-status"),
  diagLogsView: document.getElementById("diag-logs-view"),
  toast: document.getElementById("toast"),
};

let toastTimer = null;
function showToast(msg) {
  els.toast.textContent = msg;
  els.toast.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => els.toast.classList.remove("show"), 2600);
}

function normalizeExe(pathOrCmd) {
  if (!pathOrCmd) return "";
  const clean = pathOrCmd.trim().toLowerCase().replace(/^["']|["']$/g, "");
  const parts = clean.split(/[\\/]/);
  return parts[parts.length - 1] || clean;
}

function colorForText(name) {
  const palette = ["#0ea5e9", "#10b981", "#f59e0b", "#8b5cf6", "#ec4899", "#3b82f6"];
  let hash = 0;
  for (let i = 0; i < name.length; i += 1) {
    hash = (hash * 31 + name.charCodeAt(i)) | 0;
  }
  return palette[Math.abs(hash) % palette.length];
}

function getGroupingMode() {
  return state.config?.settings?.windowGrouping || "stacked";
}

const CYBER_NEON_PRESETS = [
  { name: "Cian Neón", hex: "#22d3ee" },
  { name: "Violeta", hex: "#a855f7" },
  { name: "Magenta", hex: "#ec4899" },
  { name: "Rojo Láser", hex: "#ef4444" },
  { name: "Naranja", hex: "#f97316" },
  { name: "Ámbar", hex: "#f59e0b" },
  { name: "Verde Neón", hex: "#22c55e" },
  { name: "Azul Eléctrico", hex: "#3b82f6" },
  { name: "Turquesa", hex: "#14b8a6" },
  { name: "Blanco Hielo", hex: "#f8fafc" },
];

function normalizeHexColor(raw, fallback = "#22d3ee") {
  if (typeof raw !== "string") return fallback;
  let s = raw.trim();
  if (!s.startsWith("#")) s = `#${s}`;
  if (/^#[0-9a-fA-F]{3}$/.test(s)) {
    s = `#${s[1]}${s[1]}${s[2]}${s[2]}${s[3]}${s[3]}`;
  }
  return /^#[0-9a-fA-F]{6}$/.test(s) ? s.toLowerCase() : fallback;
}

function hexToRgbTriplet(hex) {
  const clean = normalizeHexColor(hex).slice(1);
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  return `${r}, ${g}, ${b}`;
}

function applyCyberNeonColor(hex) {
  const norm = normalizeHexColor(hex, "#22d3ee");
  const rgb = hexToRgbTriplet(norm);
  document.documentElement.style.setProperty("--neon-hex", norm);
  document.documentElement.style.setProperty("--neon-rgb", rgb);
  if (document.body) {
    document.body.style.setProperty("--neon-hex", norm);
    document.body.style.setProperty("--neon-rgb", rgb);
  }
  return norm;
}

function renderCyberNeonSwatches(selectedHex) {
  const norm = normalizeHexColor(selectedHex, "#22d3ee");
  state.draftCyberNeonColor = norm;
  if (els.cyberNeonPreviewPill) {
    els.cyberNeonPreviewPill.textContent = norm.toUpperCase();
    els.cyberNeonPreviewPill.style.color = norm;
    els.cyberNeonPreviewPill.style.borderColor = norm;
  }
  if (els.setCyberNeonPicker) els.setCyberNeonPicker.value = norm;
  if (els.setCyberNeonHex && document.activeElement !== els.setCyberNeonHex) {
    els.setCyberNeonHex.value = norm.toUpperCase();
  }
  if (!els.cyberNeonSwatches) return;
  els.cyberNeonSwatches.innerHTML = "";
  for (const preset of CYBER_NEON_PRESETS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `neon-swatch${preset.hex.toLowerCase() === norm ? " active" : ""}`;
    btn.title = `${preset.name} (${preset.hex.toUpperCase()})`;
    btn.setAttribute("aria-label", preset.name);
    btn.style.background = preset.hex;
    btn.style.setProperty("--swatch-color", preset.hex);
    btn.addEventListener("click", () => {
      applyCyberNeonColor(preset.hex);
      renderCyberNeonSwatches(preset.hex);
      if (els.setCyberNeonHex) els.setCyberNeonHex.value = preset.hex.toUpperCase();
    });
    els.cyberNeonSwatches.appendChild(btn);
  }
}

function normalizeIconTheme(raw) {
  const t = String(raw || "original").toLowerCase().trim();
  if (t === "dashboard-icons") return "dashboard-color";
  if (t === "dashboard-mono" || t === "minimal-mono") return "minimal-white";
  if (t === "neon-glyph") return "neon-glow";
  const valid = new Set([
    "original",
    "dashboard-color",
    "minimal-white",
    "minimal-dark",
    "pixel-art",
    "neon-glow",
  ]);
  return valid.has(t) ? t : "original";
}

function updateIconPackStatusUi(customMessage = null, kind = "") {
  if (!els.iconPackStatus) return;
  els.iconPackStatus.className = `icon-pack-status${kind ? ` ${kind}` : ""}`;
  if (customMessage) {
    els.iconPackStatus.textContent = customMessage;
    return;
  }
  const pack = state.localIconPack;
  if (!pack || !pack.syncedCount) {
    els.iconPackStatus.textContent =
      "Aún sin sincronizar · Pulsa \"↻ Actualizar iconos\" para descargar solo los iconos de los programas que tienes instalados.";
    return;
  }
  let when = "";
  if (pack.updatedAt) {
    const dt = new Date(pack.updatedAt);
    if (!Number.isNaN(dt.getTime())) {
      when = ` · Última act.: ${dt.toLocaleTimeString("es-ES", {
        hour: "2-digit",
        minute: "2-digit",
      })}`;
    }
  }
  els.iconPackStatus.className = "icon-pack-status ready";
  els.iconPackStatus.textContent = `✓ ${pack.syncedCount} programas sincronizados localmente (${pack.diskKb || 0} KB)${when} · Solo tus apps detectadas`;
}

async function loadLocalIconPack() {
  try {
    const bundle = await invokeCmd("get_local_icon_pack_bundle");
    if (bundle) {
      state.localIconPack = bundle;
      setLocalIconPackBundle(bundle);
      updateIconPackStatusUi();
    }
  } catch {
    // mantener fallback seguro
  }
}

async function syncLocalIconPack(force = false, silent = false) {
  if (state.iconPackSyncing) return null;
  state.iconPackSyncing = true;
  if (els.btnSyncIconPack) {
    els.btnSyncIconPack.disabled = true;
    els.btnSyncIconPack.textContent = "↻ Buscando apps…";
  }
  updateIconPackStatusUi(
    "Escaneando tus programas instalados y recopilando solo sus iconos desde dashboardicons.com…",
    "syncing"
  );
  try {
    const report = await invokeCmd("sync_local_icon_pack", { force });
    if (report && report.bundle) {
      state.localIconPack = report.bundle;
      setLocalIconPackBundle(report.bundle);
      // Invalidate installed apps UI cache too so new programs appear immediately
      state.installedApps.loaded = false;
      updateIconPackStatusUi();
      await renderDockItems();
      if (els.itemModal.classList.contains("open")) {
        renderIconPicker();
      }
      if (!silent) {
        const msg =
          report.downloadedNew > 0
            ? `Iconos actualizados: ${report.downloadedNew} nuevos · ${report.totalCached} programas locales (${report.diskKb} KB)`
            : `Tus iconos ya están al día (${report.totalCached} programas locales · ${report.diskKb} KB)`;
        showToast(msg);
      }
      return report;
    }
    return null;
  } catch (err) {
    updateIconPackStatusUi(`Error actualizando iconos: ${String(err)}`, "error");
    if (!silent) showToast(`Error actualizando iconos: ${String(err)}`);
    return null;
  } finally {
    state.iconPackSyncing = false;
    if (els.btnSyncIconPack) {
      els.btnSyncIconPack.disabled = false;
      els.btnSyncIconPack.textContent = "↻ Actualizar iconos";
    }
  }
}

function applyDockletTheme(mode) {
  const data = document.body.dataset;
  data.dockletTheme = resolveDockletTheme(data.theme, data.iconTheme, mode);
}

function applySettingsToDom(settings) {
  document.body.dataset.theme = settings.theme || "obsidian-glass";
  document.body.dataset.iconTheme = normalizeIconTheme(settings.iconTheme || "original");
  applyDockletTheme(settings.dockletTheme);
  applyCyberNeonColor(settings.cyberNeonColor || "#22d3ee");
  document.body.dataset.position = settings.position || "bottom";
  document.body.dataset.reflections = String(Boolean(settings.showReflections));
  document.body.dataset.runningBadge = String(settings.showRunningBadge !== false);
  document.documentElement.style.setProperty("--dock-opacity", String(settings.opacity ?? 0.8));
  document.documentElement.style.setProperty(
    "--icon-base-size",
    `${Math.max(28, Number(settings.iconSize ?? 50))}px`
  );
  document.documentElement.style.setProperty(
    "--edge-offset",
    `${Math.max(0, Number(settings.edgeOffsetPx ?? 12))}px`
  );

  els.aiDocklet.hidden = !settings.showAiDocklet;
  els.aiSep.hidden = !settings.showAiDocklet;
  els.clockDocklet.hidden = !settings.showClockDocklet;

  const showRam = settings.showRamDocklet !== false;
  const showCpu = settings.showCpuDocklet !== false;
  const showGpu = settings.showGpuDocklet !== false;
  const showDisk = settings.showDiskDocklet !== false;
  els.hwRam.hidden = !showRam;
  els.hwCpu.hidden = !showCpu;
  els.hwGpu.hidden = !showGpu;
  els.hwDisks.hidden = !showDisk;
  els.hwDocklet.hidden = !(showRam || showCpu || showGpu || showDisk);

  renderSelectedDisksInDock(settings.selectedDisks, showDisk);

  els.powerPlanDocklet.hidden = !settings.showPowerPlanDocklet;
  els.weatherDocklet.hidden = settings.showWeatherDocklet === false;
  els.devPortsDocklet.hidden = settings.showDevPortsDocklet === false;
  els.systemTrayStrip.hidden = settings.showSystemTrayBar === false;

  els.btnToggleTaskbar.classList.toggle("active", Boolean(settings.hideWindowsTaskbar));
  els.taskbarTooltip.textContent = settings.hideWindowsTaskbar
    ? "Mostrar barra de Windows"
    : "Ocultar barra de Windows";

  syncHitRect();
}

async function resolveBaseIconForTarget(item, hwnd = null) {
  if (item.icon) {
    const resolved = resolveIconToken(item.icon);
    if (resolved) return resolved;
  }
  if (item.kind === "url") {
    return { type: "svg", content: getPresetSvg("svg:browser") };
  }
  const key = item.target ? item.target.toLowerCase() : hwnd ? `hwnd:${hwnd}` : "";
  if (key) {
    const cached = state.iconDataCache.get(key);
    if (cached) {
      return { type: "img", content: cached };
    }
    const lastFail = state.iconFailedAt.get(key) || 0;
    // Si falló antes, reintentar tras 4s (o inmediatamente si ahora tenemos HWND vivo de la ventana abierta)
    const shouldTry = Date.now() - lastFail > 4000 || (Boolean(hwnd) && lastFail > 0 && Date.now() - lastFail > 1200);
    if (shouldTry) {
      const dataUrl = await invokeCmd("extract_icon", {
        path: item.target || "",
        hwnd: hwnd || null,
      });
      if (dataUrl) {
        state.iconDataCache.set(key, dataUrl);
        state.iconFailedAt.delete(key);
        return { type: "img", content: dataUrl };
      }
      state.iconFailedAt.set(key, Date.now());
    }
  }
  if (item.kind === "folder") {
    return { type: "svg", content: getPresetSvg("svg:folder") };
  }
  return {
    type: "letter",
    content: (item.name || "A").slice(0, 2).toUpperCase(),
    missingIcon: Boolean(item.target || hwnd),
  };
}

async function resolveIconForTarget(item, hwnd = null) {
  const iconTheme = normalizeIconTheme(state.config?.settings?.iconTheme || "original");
  const baseInfo = await resolveBaseIconForTarget(item, hwnd);
  if (iconTheme === "original") {
    // Si el acceso tiene un token `dash:` roto/no cacheado (ej. `dash:dota` o `dash:anti`),
    // ofrecer respaldo con el icono real sincronizado para no caer en iniciales.
    if (item.icon?.startsWith("dash:") && baseInfo.type === "remote-svg") {
      const smartFb = resolveThemedIconForApp(item, "dashboard-color");
      if (smartFb?.source === "local-pack") {
        return { ...smartFb, fallback: baseInfo };
      }
      return { ...baseInfo, fallback: smartFb || null };
    }
    return baseInfo;
  }
  const themed = resolveThemedIconForApp(item, iconTheme);
  // Si el usuario eligió manualmente un icono `dash:` / `lobe:` / `svg:` en modos de color/neón,
  // respetarlo SOLO si es válido; si es un `dash:` roto/no cacheado y tenemos el SVG local real, usar el local.
  if (
    item.icon &&
    (iconTheme === "dashboard-color" || iconTheme === "neon-glow") &&
    (item.icon.startsWith("dash:") || item.icon.startsWith("lobe:") || item.icon.startsWith("svg:"))
  ) {
    if (
      item.icon.startsWith("dash:") &&
      !hasLocalIconKey(item.icon.slice(5)) &&
      themed?.source === "local-pack"
    ) {
      return { ...themed, fallback: baseInfo };
    }
    return { ...baseInfo, fallback: themed || baseInfo };
  }
  if (!themed) {
    return baseInfo;
  }
  return { ...themed, fallback: baseInfo };
}

function applySolidToneClass(el, solidTone) {
  if (!el || !solidTone) return;
  if (solidTone === "pure-white") el.classList.add("icon-solid-pure-white");
  else if (solidTone === "force-white") el.classList.add("icon-solid-force-white");
  else if (solidTone === "mono-soft-white") el.classList.add("icon-solid-soft-white");
  else if (solidTone === "force-dark") el.classList.add("icon-solid-force-dark");
  else if (solidTone === "mono-soft-dark") el.classList.add("icon-solid-soft-dark");
}

function buildVisualElement(iconInfo, name) {
  const wrap = document.createElement("div");
  wrap.className = "dock-item-visual";
  if (iconInfo.type === "img") {
    const img = document.createElement("img");
    img.src = iconInfo.content;
    img.alt = name;
    applySolidToneClass(img, iconInfo.solidTone);
    wrap.appendChild(img);
  } else if (iconInfo.type === "remote-svg") {
    const img = document.createElement("img");
    img.src = iconInfo.url;
    img.alt = name;
    // Sin loading="lazy" en los iconos del dock: WebView2 no debe diferir iconos mientras el dock se oculta/revela
    if (iconInfo.mono) img.classList.add("icon-mono-adaptive");
    applySolidToneClass(img, iconInfo.solidTone);
    img.onerror = () => {
      if (iconInfo.fallback && iconInfo.fallback.url !== iconInfo.url) {
        const fbNode = buildVisualElement({ ...iconInfo.fallback, fallback: null }, name);
        wrap.replaceWith(fbNode);
        return;
      }
      wrap.style.background = `linear-gradient(145deg, ${colorForText(name)}, rgba(15,23,42,0.85))`;
      wrap.innerHTML = `<span class="dock-item-letter">${escapeHtml((name || "A").slice(0, 2).toUpperCase())}</span>`;
    };
    wrap.appendChild(img);
  } else if (iconInfo.type === "pixel-font") {
    const glyph = document.createElement("i");
    glyph.className = `hn ${iconInfo.cls} dock-pixel-glyph`;
    glyph.setAttribute("aria-hidden", "true");
    wrap.appendChild(glyph);
  } else if (iconInfo.type === "svg" && iconInfo.content) {
    wrap.innerHTML = iconInfo.content;
  } else {
    wrap.style.background = `linear-gradient(145deg, ${colorForText(name)}, rgba(15,23,42,0.85))`;
    const span = document.createElement("span");
    span.className = "dock-item-letter";
    span.textContent = iconInfo.content;
    wrap.appendChild(span);
  }
  return wrap;
}

const SHELL_EXES = new Set(["powershell", "pwsh", "cmd", "wt", "windowsterminal"]);

const GENERIC_APP_TOKENS = new Set([
  "app",
  "apps",
  "application",
  "launcher",
  "update",
  "updater",
  "setup",
  "client",
  "desktop",
  "browser",
  "windows",
  "microsoft",
  "google",
  "program",
  "files",
  "system32",
]);

const EXE_ALIAS_GROUPS = [
  ["wt", "windowsterminal", "powershell", "pwsh", "cmd"],
  ["chrome", "chrome_proxy"],
  ["msedge", "msedge_proxy"],
  ["brave"],
  ["firefox"],
  ["opera"],
  ["code", "code-insiders"],
  ["windsurf"],
  ["cursor"],
  ["antigravity", "antigravity ide"],
  ["ms-teams", "msteams", "teams"],
  ["outlook", "olk"],
  ["winword", "word"],
  ["excel"],
  ["powerpnt", "powerpoint"],
  ["calc", "calculatorapp", "calculator"],
  ["systemsettings", "ms-settings"],
  ["whatsapp", "whatsapp.root"],
  ["spotify"],
  ["discord", "discordptb", "discordcanary"],
  ["telegram"],
  ["slack"],
  ["notion"],
  ["obsidian"],
  ["figma"],
  ["steam", "steamwebhelper"],
  ["epicgameslauncher"],
  ["obs64", "obs32", "obs"],
  ["idea64", "idea"],
  ["pycharm64", "pycharm"],
  ["webstorm64", "webstorm"],
  ["7zfm", "7zg"],
  ["notepad"],
  ["mspaint"],
  ["photos", "microsoft.photos"],
  ["snippingtool", "screenclippinghost"],
  ["vlc"],
  ["blender"],
  ["dockerdesktop", "docker desktop"],
  ["chatgpt"],
  ["claude"],
  ["codex"],
];

const EXE_GROUP_LOOKUP = new Map();
EXE_ALIAS_GROUPS.forEach((group, idx) => {
  for (const name of group) {
    EXE_GROUP_LOOKUP.set(name, idx);
  }
});

function normalizeExeStem(pathOrCmd) {
  const base = normalizeExe(pathOrCmd);
  if (!base) return "";
  return base.replace(/\.(exe|lnk|cmd|bat|com|url|msc)$/i, "");
}

function normalizeAlnumToken(text) {
  return String(text || "")
    .toLowerCase()
    .replace(/\.(exe|lnk|cmd|bat)$/i, "")
    .replace(/[^a-z0-9]/g, "");
}

function extractSquirrelTargetStem(args) {
  if (!args) return "";
  const m = String(args).match(/--processStart(?:=|\s+)["']?([^"'\s]+)["']?/i);
  return m && m[1] ? normalizeExeStem(m[1]) : "";
}

function extractCliCommandKeyword(args) {
  if (!args) return "";
  const m = String(args).match(/(?:-Command|-c|\/k|\/c)\s+["']?([a-z0-9._-]+)/i);
  return m && m[1] ? m[1].toLowerCase() : "";
}

function extractAppInstallDir(fullPath) {
  if (!fullPath) return "";
  const clean = String(fullPath).trim().toLowerCase().replace(/^["']|["']$/g, "").replace(/\//g, "\\");
  const idx = clean.lastIndexOf("\\");
  if (idx <= 2) return "";
  let dir = clean.slice(0, idx);
  // Si es subcarpeta versionada de Electron/Squirrel (ej. ...\discord\app-1.0.9168 o ...\bin), subir 1 nivel
  const parts = dir.split("\\").filter(Boolean);
  if (parts.length >= 2) {
    const last = parts[parts.length - 1];
    if (/^(app-[\d.]+|bin|application|current|win64|x64|binaries)$/i.test(last)) {
      parts.pop();
      dir = parts.join("\\");
    }
  }
  const genericRoots = new Set([
    "c:\\windows",
    "c:\\windows\\system32",
    "c:\\windows\\syswow64",
    "c:\\program files",
    "c:\\program files (x86)",
  ]);
  if (
    genericRoots.has(dir) ||
    dir.endsWith("\\appdata\\local\\programs") ||
    dir.endsWith("\\appdata\\local\\microsoft\\windowsapps") ||
    dir.endsWith("\\desktop") ||
    dir.endsWith("\\start menu\\programs")
  ) {
    return "";
  }
  return dir;
}

function getEffectiveItemStem(item) {
  if (!item || !item.target) return "";
  const raw = item.target.trim().toLowerCase();
  if (raw.startsWith("ms-settings:")) return "ms-settings";
  const rawStem = normalizeExeStem(raw);
  if (rawStem === "update" || rawStem === "squirrel") {
    const sq = extractSquirrelTargetStem(item.args);
    if (sq) return sq;
  }
  return rawStem;
}

function getFolderLeafName(pathStr) {
  if (!pathStr) return "";
  const clean = String(pathStr).trim().replace(/[\\/]+$/, "");
  const parts = clean.split(/[\\/]/).filter(Boolean);
  return (parts[parts.length - 1] || "").toLowerCase();
}

function isWindowMatchingByName(item, win, winStem) {
  const itemName = String(item.name || "").trim().toLowerCase();
  const nameToken = normalizeAlnumToken(itemName);
  const winToken = normalizeAlnumToken(winStem);
  if (!nameToken || nameToken.length < 3 || GENERIC_APP_TOKENS.has(nameToken)) return false;

  // 1) Coincidencia directa entre nombre fijado y nombre de ejecutable (ej. "WhatsApp" <-> "whatsapp.root.exe")
  if (winToken && winToken.length >= 3 && !GENERIC_APP_TOKENS.has(winToken)) {
    if (winToken === nameToken) return true;
    if (winToken.length >= 6 && nameToken.startsWith(winToken)) return true;
    if (nameToken.length >= 6 && winToken.startsWith(nameToken)) return true;
  }

  // 2) Coincidencia por título de ventana exacto o sufijo estándar "Documento - NombreApp"
  const titleLow = String(win.title || "").trim().toLowerCase();
  if (titleLow && itemName.length >= 4) {
    if (
      titleLow === itemName ||
      titleLow.endsWith(` - ${itemName}`) ||
      titleLow.endsWith(` — ${itemName}`) ||
      titleLow.endsWith(` | ${itemName}`)
    ) {
      return true;
    }
  }
  return false;
}

/**
 * Asigna ventanas activas a los iconos fijados en 2 pasadas exclusivas (específico -> general),
 * de modo que cada app abierta que coincida con un icono fijado se fusione en su posición fijada
 * sin duplicarse en la sección de apps abiertas.
 */
function assignRunningWindowsToPinned(pinnedItems, runningWindows, mergeEnabled) {
  const byItemId = new Map();
  const claimedHwnds = new Set();

  if (!mergeEnabled || !Array.isArray(pinnedItems) || !Array.isArray(runningWindows)) {
    return { byItemId, claimedHwnds };
  }

  const claim = (itemId, win) => {
    if (claimedHwnds.has(win.hwnd)) return;
    claimedHwnds.add(win.hwnd);
    if (!byItemId.has(itemId)) byItemId.set(itemId, []);
    byItemId.get(itemId).push(win);
  };

  const candidates = pinnedItems.filter(
    (item) => item && item.kind !== "separator" && item.kind !== "url" && item.target
  );

  // PASADA 1: coincidencias exactas y específicas (CLI dedicado, carpeta específica, .exe exacto)
  for (const item of candidates) {
    if (item.kind === "folder") {
      const leaf = getFolderLeafName(item.target);
      const itemNameLow = String(item.name || "").trim().toLowerCase();
      for (const w of runningWindows) {
        if (claimedHwnds.has(w.hwnd)) continue;
        if (normalizeExeStem(w.exeName) !== "explorer") continue;
        const titleLow = String(w.title || "").trim().toLowerCase();
        if (
          (leaf && (titleLow === leaf || titleLow.startsWith(`${leaf} -`) || titleLow.includes(leaf))) ||
          (itemNameLow && (titleLow === itemNameLow || titleLow.startsWith(`${itemNameLow} -`)))
        ) {
          claim(item.id, w);
        }
      }
      continue;
    }

    const itemStem = getEffectiveItemStem(item);
    const cliKeyword = SHELL_EXES.has(itemStem) ? extractCliCommandKeyword(item.args) : "";

    if (cliKeyword) {
      // Lanzadores de CLI dedicados (ej. Claude Code, Codex, Gemini en PowerShell):
      // reclaman SOLO las terminales cuyo título corresponda a ese comando.
      for (const w of runningWindows) {
        if (claimedHwnds.has(w.hwnd)) continue;
        const winStem = normalizeExeStem(w.exeName || w.exePath);
        if (!SHELL_EXES.has(winStem)) continue;
        const titleLow = String(w.title || "").toLowerCase();
        if (titleLow.includes(cliKeyword)) {
          claim(item.id, w);
        }
      }
      continue;
    }

    // No reclamar explorer/shells genéricos en la pasada 1 para dejar que carpetas y CLIs específicos tengan prioridad
    if (!itemStem || itemStem === "explorer" || SHELL_EXES.has(itemStem)) {
      continue;
    }

    for (const w of runningWindows) {
      if (claimedHwnds.has(w.hwnd)) continue;
      const winStem = normalizeExeStem(w.exeName || w.exePath);
      if (winStem && winStem === itemStem) {
        claim(item.id, w);
      }
    }
  }

  // PASADA 2: fusión inteligente (familias de alias, carpeta de instalación compartida,
  // Terminal/Explorador genérico y coincidencia limpia por nombre para apps UWP/Store/lanzadores)
  for (const item of candidates) {
    if (item.kind === "folder") continue;
    const itemStem = getEffectiveItemStem(item);
    const cliKeyword = SHELL_EXES.has(itemStem) ? extractCliCommandKeyword(item.args) : "";
    if (cliKeyword) continue; // ya procesado en pasada 1

    const itemGroup = EXE_GROUP_LOOKUP.has(itemStem) ? EXE_GROUP_LOOKUP.get(itemStem) : -1;
    const itemDir = extractAppInstallDir(item.target);

    for (const w of runningWindows) {
      if (claimedHwnds.has(w.hwnd)) continue;
      const winStem = normalizeExeStem(w.exeName || w.exePath);
      if (!winStem) continue;

      // 2a) Explorer genérico o shell genérico (Terminal / PowerShell / Windows Terminal)
      if (itemStem === "explorer" && winStem === "explorer") {
        claim(item.id, w);
        continue;
      }

      // 2b) Familia de ejecutables equivalentes (wt <-> WindowsTerminal, outlook <-> olk, obs64 <-> obs32, etc.)
      const winGroup = EXE_GROUP_LOOKUP.has(winStem) ? EXE_GROUP_LOOKUP.get(winStem) : -2;
      if (itemGroup >= 0 && itemGroup === winGroup) {
        claim(item.id, w);
        continue;
      }

      // 2c) Carpeta de instalación dedicada compartida (ej. ...\Discord\Update.exe <-> ...\Discord\app-1.0.x\Discord.exe)
      if (itemDir) {
        const winDir = extractAppInstallDir(w.exePath);
        if (winDir && (winDir === itemDir || winDir.startsWith(`${itemDir}\\`) || itemDir.startsWith(`${winDir}\\`))) {
          claim(item.id, w);
          continue;
        }
      }

      // 2d) Coincidencia limpia por nombre (UWP, accesos directos .lnk heredados o launchers con otro nombre)
      if (isWindowMatchingByName(item, w, winStem)) {
        claim(item.id, w);
      }
    }
  }

  return { byItemId, claimedHwnds };
}

// ==================== POPOVER DE SESIONES ACTIVAS (MODO APILADO) ====================
function cancelPopoverHide() {
  if (state.popover.hideTimer) {
    clearTimeout(state.popover.hideTimer);
    state.popover.hideTimer = null;
  }
}

function schedulePopoverHide(delay = 220) {
  cancelPopoverHide();
  state.popover.hideTimer = setTimeout(() => {
    closeSessionsPopover();
  }, delay);
}

function closeSessionsPopover() {
  cancelPopoverHide();
  if (state.popover.anchorEl) {
    state.popover.anchorEl.classList.remove("popover-active");
  }
  state.popover.open = false;
  state.popover.anchorEl = null;
  els.sessionsPopover.classList.remove("open");
  syncHitRect();
}

function positionSessionsPopover(anchorEl) {
  const pos = state.config?.settings?.position || "bottom";
  const aRect = anchorEl.getBoundingClientRect();
  const pw = els.sessionsPopover.offsetWidth || 288;
  const ph = els.sessionsPopover.offsetHeight || 160;

  let left = aRect.left + aRect.width / 2 - pw / 2;
  let top = aRect.top - ph - 16;

  if (pos === "top") {
    top = aRect.bottom + 16;
  } else if (pos === "left") {
    left = aRect.right + 16;
    top = aRect.top + aRect.height / 2 - ph / 2;
  } else if (pos === "right") {
    left = aRect.left - pw - 16;
    top = aRect.top + aRect.height / 2 - ph / 2;
  }

  left = Math.min(Math.max(10, left), window.innerWidth - pw - 10);
  top = Math.min(Math.max(8, top), window.innerHeight - ph - 8);
  els.sessionsPopover.style.left = `${left}px`;
  els.sessionsPopover.style.top = `${top}px`;
}

function openSessionsPopover(anchorEl, appName, windows, launchTarget = null, launchArgs = null) {
  if (!windows || windows.length === 0) return;
  cancelPopoverHide();

  if (state.popover.anchorEl && state.popover.anchorEl !== anchorEl) {
    state.popover.anchorEl.classList.remove("popover-active");
  }

  state.popover.open = true;
  state.popover.anchorEl = anchorEl;
  state.popover.appName = appName;
  state.popover.windows = windows;
  state.popover.launchTarget = launchTarget;
  state.popover.launchArgs = launchArgs;
  anchorEl.classList.add("popover-active");

  els.sessionsPopover.innerHTML = "";

  const header = document.createElement("div");
  header.className = "sessions-header";
  header.innerHTML = `
    <div class="sessions-title-wrap">
      <span class="sessions-live-dot"></span>
      <span class="sessions-app-name">${escapeHtml(appName)}</span>
      <span class="sessions-count-pill">${windows.length}</span>
    </div>
  `;

  if (launchTarget) {
    const newBtn = document.createElement("button");
    newBtn.type = "button";
    newBtn.className = "btn btn-xs";
    newBtn.textContent = "+ Nueva";
    newBtn.addEventListener("click", async (ev) => {
      ev.stopPropagation();
      try {
        await invokeCmd("launch_dock_item", { target: launchTarget, args: launchArgs || null });
      } catch (err) {
        showToast(String(err));
      }
      closeSessionsPopover();
    });
    header.appendChild(newBtn);
  }

  const list = document.createElement("div");
  list.className = "sessions-list";

  for (const win of windows) {
    const row = document.createElement("div");
    row.className = "session-row";
    if (win.isForeground) row.classList.add("is-fg");
    if (win.isMinimized) row.classList.add("is-min");

    const stateLabel = win.isForeground
      ? "Activa en primer plano"
      : win.isMinimized
      ? "Minimizada"
      : "Sesión abierta";

    row.innerHTML = `
      <span class="session-status-dot"></span>
      <div class="session-meta">
        <span class="session-win-title" title="${escapeHtml(win.title)}">${escapeHtml(win.title)}</span>
        <span class="session-win-state">${stateLabel}</span>
      </div>
      <button type="button" class="session-close-btn" title="Cerrar ventana">×</button>
    `;

    row.addEventListener("click", () => {
      closeSessionsPopover();
      activateWindows([win]);
    });

    row.querySelector(".session-close-btn").addEventListener("click", async (ev) => {
      ev.stopPropagation();
      await invokeCmd("close_window", { hwnd: win.hwnd });
      closeSessionsPopover();
      setTimeout(pollSystemAndWindows, 180);
    });

    list.appendChild(row);
  }

  els.sessionsPopover.append(header, list);
  els.sessionsPopover.classList.add("open");
  positionSessionsPopover(anchorEl);
  syncHitRect();
}

function attachRunningIndicators(el, windows, stackedMode) {
  const count = windows.length;
  const badge = document.createElement("span");
  badge.className = "running-badge";
  if (stackedMode && count > 1) {
    badge.textContent = String(count);
    el.classList.add("is-multi");
  }

  const dot = document.createElement("span");
  dot.className = "running-dot";

  if (count > 0) {
    el.classList.add("is-running");
    if (windows.some((w) => w.isForeground)) {
      el.classList.add("is-foreground");
    }
  }

  return { badge, dot };
}

async function activateWindows(windows, toggle = false) {
  try {
    await focusWindows(windows, toggle);
  } catch (error) {
    showToast(String(error));
  }
  await pollSystemAndWindows();
}

function computeAdaptiveSizes(itemCountOverride = null) {
  if (!state.config?.settings) return;
  const s = state.config.settings;
  const desiredSize = Math.max(28, Number(s.iconSize ?? 50));
  const desiredMag = Math.max(1.0, Number(s.magnification ?? 1.62));
  const isVertical = s.position === "left" || s.position === "right";
  const itemCount =
    itemCountOverride !== null
      ? itemCountOverride
      : document.querySelectorAll(".dock-item").length;

  if (itemCount <= 0) {
    state.adaptiveIconSize = desiredSize;
    state.adaptiveMaxScale = desiredMag;
    return;
  }

  // Medir el espacio ocupado por módulos fijos (IA, Hardware, Energía, Reloj, Cajón, separadores)
  let chromeSpan = 40;
  const fixedEls = [
    els.aiDocklet,
    els.hwDocklet,
    els.powerPlanDocklet,
    els.devPortsDocklet,
    els.weatherDocklet,
    els.clockDocklet,
    els.controlsDrawer,
  ];
  for (const el of fixedEls) {
    if (!el || el.hidden) continue;
    const r = el.getBoundingClientRect();
    chromeSpan += (isVertical ? r.height : r.width) + 10;
  }
  const sepCount = document.querySelectorAll(".dock-separator:not([hidden])").length;
  chromeSpan += sepCount * 14;

  const viewportSpan = Math.max(320, (isVertical ? window.innerHeight : window.innerWidth) - 36);
  const gapPerItem = 6;
  const maxForIcons = Math.max(140, viewportSpan - chromeSpan);
  const neededForIcons = itemCount * (desiredSize + gapPerItem);

  let effSize = desiredSize;
  let effMag = desiredMag;

  // Adaptabilidad estilo macOS: si el dock se acerca al borde del monitor, escalar suavemente
  // los iconos y limitar el pico de magnificación para que jamás se recorte ni desborde la barra.
  if (neededForIcons > maxForIcons) {
    effSize = Math.max(26, Math.floor(maxForIcons / itemCount - gapPerItem));
    const ratio = effSize / desiredSize;
    effMag = 1.0 + (desiredMag - 1.0) * Math.max(0.35, ratio);
  } else {
    const spare = maxForIcons - neededForIcons;
    const magExtraNeeded = desiredSize * (desiredMag - 1.0) * 2.1;
    if (magExtraNeeded > 0 && spare < magExtraNeeded) {
      const capRatio = Math.max(0.25, spare / magExtraNeeded);
      effMag = 1.0 + (desiredMag - 1.0) * capRatio;
    }
  }

  state.adaptiveIconSize = effSize;
  state.adaptiveMaxScale = effMag;
  document.documentElement.style.setProperty("--icon-base-size", `${effSize}px`);
}

function makeWindowsSignature(windows) {
  if (!Array.isArray(windows) || windows.length === 0) return "";
  return windows
    .map(
      (w) =>
        `${w.hwnd}|${w.ownerPid}|${w.exeName}|${w.isForeground ? 1 : 0}|${w.isMinimized ? 1 : 0}|${w.title}`
    )
    .join(";;");
}

// ==================== RENDERIZADO DE ITEMS FIJADOS Y VENTANAS ACTIVAS ====================
async function renderDockItems() {
  if (!state.config) return false;
  const mySeq = ++state.renderSeq;
  const grouping = getGroupingMode();
  const isStacked = grouping === "stacked";
  const mergePinned = state.config.settings.mergePinnedRunning !== false;

  // Asignar ventanas abiertas a los iconos fijados en 2 pasadas para fusionarlas en su posición fijada sin duplicados
  const assigned = assignRunningWindowsToPinned(
    state.config.items,
    state.runningWindows,
    mergePinned
  );
  const claimedHwnds = new Set();
  const pinnedExes = new Set();
  const pinnedPlan = [];

  for (const item of state.config.items) {
    if (item.kind === "separator") {
      pinnedPlan.push({ isSep: true, item });
      continue;
    }

    if (item.target && item.kind !== "url") {
      const stem = getEffectiveItemStem(item);
      if (stem) pinnedExes.add(stem);
    }

    const allMatches = assigned.byItemId.get(item.id) || [];
    const boundWindows = !mergePinned
      ? []
      : isStacked
      ? allMatches
      : allMatches.length > 0
      ? [allMatches[0]]
      : [];

    for (const w of boundWindows) {
      claimedHwnds.add(w.hwnd);
    }
    pinnedPlan.push({ isSep: false, item, allMatches, boundWindows });
  }

  // Preparar entradas de ventanas activas no reclamadas
  const runningEntries = [];
  if (state.config.settings.showRunningApps) {
    const remaining = state.runningWindows.filter((w) => !claimedHwnds.has(w.hwnd));
    if (isStacked) {
      const byGroupKey = new Map();
      for (const w of remaining) {
        const stem = normalizeExeStem(w.exeName || w.exePath);
        if (!stem) continue;
        const grpIdx = EXE_GROUP_LOOKUP.has(stem) ? EXE_GROUP_LOOKUP.get(stem) : -1;
        const gKey = grpIdx >= 0 ? `alias:${grpIdx}` : `exe:${stem}`;
        if (!byGroupKey.has(gKey)) byGroupKey.set(gKey, []);
        byGroupKey.get(gKey).push(w);
      }
      for (const [gKey, group] of byGroupKey.entries()) {
        runningEntries.push({
          key: `group:${gKey}`,
          appName: group[0].exeName.replace(/\.exe$/i, ""),
          windows: group,
          exePath: group.find((w) => w.exePath)?.exePath || "",
          isExtraInstance: false,
        });
        if (runningEntries.length >= 10) break;
      }
    } else {
      for (const w of remaining) {
        runningEntries.push({
          key: `win:${w.hwnd}`,
          appName: w.title,
          windows: [w],
          exePath: w.exePath,
          isExtraInstance: pinnedExes.has(normalizeExeStem(w.exeName || w.exePath)),
        });
        if (runningEntries.length >= 12) break;
      }
    }
  }

  // Resolver TODOS los iconos en paralelo (10x más rápido y sin abortar renders a mitad de camino)
  const [pinnedIcons, runningIcons] = await Promise.all([
    Promise.all(
      pinnedPlan.map((p) =>
        p.isSep ? Promise.resolve(null) : resolveIconForTarget(p.item, p.boundWindows[0]?.hwnd || null)
      )
    ),
    Promise.all(
      runningEntries.map((entry) =>
        resolveIconForTarget(
          { name: entry.appName, target: entry.exePath, kind: "app" },
          entry.windows[0]?.hwnd || null
        )
      )
    ),
  ]);

  // Una consulta que arrancó antes del hover puede terminar con la lista abierta.
  // Mantener su ancla hasta que el usuario elija la sesión o abandone el menú.
  if (mySeq !== state.renderSeq || state.popover.open) return false;

  const pinnedFrag = document.createDocumentFragment();
  const runningFrag = document.createDocumentFragment();
  const baseSize = state.adaptiveIconSize || state.config.settings.iconSize || 50;
  let renderedItemCount = 0;
  let anyMissingIcon = false;

  pinnedPlan.forEach((p, idx) => {
    const { item } = p;
    if (p.isSep) {
      const sep = document.createElement("div");
      sep.className = "dock-separator";
      sep.dataset.itemId = item.id;
      sep.addEventListener("contextmenu", (ev) => openItemContextMenu(ev, item));
      pinnedFrag.appendChild(sep);
      return;
    }

    const { allMatches, boundWindows } = p;
    const iconInfo = pinnedIcons[idx];
    if (iconInfo?.missingIcon) anyMissingIcon = true;

    const magKey = `pinned:${item.id}`;
    const prevScale = state.currentScales.get(magKey) ?? 1.0;
    const initPx = (baseSize * prevScale).toFixed(1);

    const el = document.createElement("div");
    el.className = "dock-item";
    el.dataset.magKey = magKey;
    el.dataset.itemId = item.id;
    el.style.width = `${initPx}px`;
    el.style.height = `${initPx}px`;
    el.draggable = true;

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "dock-item-btn";
    btn.appendChild(buildVisualElement(iconInfo, item.name));

    const tooltip = document.createElement("span");
    tooltip.className = "dock-tooltip";
    if (boundWindows.length === 1) {
      const t = boundWindows[0].title;
      tooltip.textContent = isStacked
        ? `${item.name} · En ejecución`
        : t.length > 36
        ? `${t.slice(0, 36)}…`
        : t;
    } else if (boundWindows.length > 1) {
      tooltip.textContent = `${item.name} · ${boundWindows.length} ventanas`;
    } else {
      tooltip.textContent = item.name;
    }

    const reflection = document.createElement("span");
    reflection.className = "dock-item-reflection";
    const { badge, dot } = attachRunningIndicators(el, boundWindows, isStacked);

    el.append(btn, badge, tooltip, reflection, dot);

    if (isStacked && boundWindows.length > 0) {
      el.addEventListener("pointerenter", () => {
        openSessionsPopover(el, item.name, boundWindows, item.target, item.args || null);
      });
      el.addEventListener("pointerleave", () => schedulePopoverHide());
    }

    btn.addEventListener("click", async () => {
      el.classList.remove("bouncing");
      void el.offsetWidth;
      el.classList.add("bouncing");

      if (boundWindows.length > 0) {
        await activateWindows(boundWindows, true);
      } else {
        try {
          await invokeCmd("launch_dock_item", {
            target: item.target,
            args: item.args || null,
          });
        } catch (err) {
          showToast(String(err));
        }
      }
    });

    el.addEventListener("contextmenu", (ev) => openItemContextMenu(ev, item, allMatches));

    // Reordenamiento interno por arrastre
    el.addEventListener("dragstart", () => {
      state.draggedItemId = item.id;
      el.style.opacity = "0.55";
    });
    el.addEventListener("dragend", () => {
      state.draggedItemId = null;
      el.style.opacity = "1";
    });
    el.addEventListener("dragover", (ev) => {
      if (state.draggedItemId && state.draggedItemId !== item.id) {
        ev.preventDefault();
      }
    });
    el.addEventListener("drop", async (ev) => {
      ev.preventDefault();
      if (!state.draggedItemId || state.draggedItemId === item.id) return;
      const items = [...state.config.items];
      const fromIdx = items.findIndex((x) => x.id === state.draggedItemId);
      const toIdx = items.findIndex((x) => x.id === item.id);
      if (fromIdx < 0 || toIdx < 0) return;
      const [moved] = items.splice(fromIdx, 1);
      items.splice(toIdx, 0, moved);
      state.config = await invokeCmd("save_dock_items", { items });
      await renderDockItems();
    });

    pinnedFrag.appendChild(el);
    renderedItemCount += 1;
  });

  const runningCount = runningEntries.length;
  runningEntries.forEach((entry, idx) => {
    const primaryWin = entry.windows[0];
    const iconInfo = runningIcons[idx];
    if (iconInfo?.missingIcon) anyMissingIcon = true;

    const prevScale = state.currentScales.get(entry.key) ?? 1.0;
    const initPx = (baseSize * prevScale).toFixed(1);

    const el = document.createElement("div");
    el.className = "dock-item";
    el.dataset.magKey = entry.key;
    el.style.width = `${initPx}px`;
    el.style.height = `${initPx}px`;

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "dock-item-btn";
    btn.appendChild(buildVisualElement(iconInfo, entry.appName));

    const tooltip = document.createElement("span");
    tooltip.className = "dock-tooltip";
    if (isStacked && entry.windows.length > 1) {
      tooltip.textContent = `${entry.appName} · ${entry.windows.length} sesiones`;
    } else {
      tooltip.textContent =
        primaryWin.title.length > 36 ? `${primaryWin.title.slice(0, 36)}…` : primaryWin.title;
    }

    const reflection = document.createElement("span");
    reflection.className = "dock-item-reflection";
    const { badge, dot } = attachRunningIndicators(el, entry.windows, isStacked);

    el.append(btn, badge, tooltip, reflection, dot);

    if (isStacked) {
      el.addEventListener("pointerenter", () => {
        openSessionsPopover(el, entry.appName, entry.windows, entry.exePath, null);
      });
      el.addEventListener("pointerleave", () => schedulePopoverHide());
    }

    btn.addEventListener("click", async () => {
      await activateWindows(entry.windows, true);
    });

    el.addEventListener("contextmenu", (ev) => {
      ev.preventDefault();
      openRunningContextMenu(ev, primaryWin, entry.windows);
    });

    runningFrag.appendChild(el);
    renderedItemCount += 1;
  });

  state.hasMissingIcons = anyMissingIcon;

  // Intercambio atómico del DOM (cero parpadeo y cero duplicación por renders concurrentes)
  els.pinnedItems.replaceChildren(pinnedFrag);
  els.runningItems.replaceChildren(runningFrag);
  els.runningSep.hidden = runningCount === 0;

  computeAdaptiveSizes(renderedItemCount);
  const adapted = state.adaptiveIconSize;
  document.querySelectorAll(".dock-item").forEach((el) => {
    const sc = state.currentScales.get(el.dataset.magKey || "") ?? 1.0;
    const px = (adapted * sc).toFixed(1);
    el.style.width = `${px}px`;
    el.style.height = `${px}px`;
  });

  syncHitRect();
  return true;
}

// ==================== DOCKLET DE MONITOR IA EN VIVO ====================
function shortLabelForSub(sub) {
  const p = (sub.provider || "").toLowerCase();
  if (p === "codex") return "Codex";
  if (p === "claude-code") return "Claude";
  if (p === "gemini") return "Gemini";
  return sub.name.slice(0, 8);
}

function ultraShortTagForSub(sub) {
  const p = (sub.provider || "").toLowerCase();
  if (p === "codex") return "CDX";
  if (p === "claude-code") return "CLD";
  if (p === "gemini") return "GEM";
  return (sub.name || "IA").replace(/\s+/g, "").slice(0, 3).toUpperCase();
}

function compactCountdown(isoString) {
  return formatShortCountdown(isoString).replace(/\s+/g, "");
}

function shortCycleTag(win) {
  if (!win) return "";
  const h = Number(win.cycleHours) || 5;
  if (h <= 6.5) return `${Math.round(h)}h`;
  if (h <= 30) return "24h";
  if (h <= 200) return "7d";
  return "30d";
}

/**
 * Elige de forma adaptativa la ventana más relevante para mostrar en la barra del dock:
 * - Si el plan solo tiene 1 ventana (ej. Claude Opus/Ultra solo 7d o Gemini Ultra 24h), usa esa.
 * - Si tiene 2 ventanas (ej. Codex 5h + 7d) y la de 5h está en 0% pero la semanal tiene uso real,
 *   muestra la semanal para que la barra siempre refleje tu avance real de un vistazo.
 */
function pickDockWindow(sub) {
  const p = sub.primaryWindow;
  const s = sub.secondaryWindow;
  if (!s) {
    return { win: p, tag: shortCycleTag(p), secondary: null };
  }
  const pPct = calcPct(p);
  const sPct = calcPct(s);
  if ((pPct === 0 && sPct > 0) || (sPct >= 80 && sPct > pPct)) {
    return { win: s, tag: shortCycleTag(s), secondary: p };
  }
  return { win: p, tag: shortCycleTag(p), secondary: s };
}

function renderAiDocklet(force = false) {
  if (!state.config) return;
  const subs = state.config.subscriptions || [];
  const style = state.config.settings?.aiDockletStyle || "compact-stack";
  const isCompact = style === "compact-stack";

  // Evitar repintar el DOM cada segundo si nada cambió (elimina parpadeos en WebView2 transparente)
  const sig =
    style +
    "|" +
    subs
      .slice(0, isCompact ? 3 : 4)
      .map((s) => {
        const p = pickDockWindow(s);
        return `${s.id}:${calcPct(p.win)}:${p.tag}:${compactCountdown(p.win.nextResetAt)}`;
      })
      .join(",");
  if (!force && sig === state.lastAiDockletSignature) {
    return;
  }
  state.lastAiDockletSignature = sig;

  els.aiDocklet.classList.toggle("style-compact", isCompact);
  const frag = document.createDocumentFragment();

  if (isCompact) {
    // Estilo 2: 1 sola columna × 3 filas ultra-compactas (Codex, Claude, Gemini)
    for (const sub of subs.slice(0, 3)) {
      const picked = pickDockWindow(sub);
      const pct = calcPct(picked.win);
      const remPct = Math.max(0, 100 - pct);
      const resetText = compactCountdown(picked.win.nextResetAt);
      const threshold = sub.alertThresholdPct || 80;
      const color =
        pct >= 95 ? "var(--meter-crit, #f87171)" : pct >= threshold ? "var(--meter-warn, #fbbf24)" :
          `var(--meter-ink, ${accentColor(sub.accentColor)})`;

      const row = document.createElement("div");
      row.className = "ai-compact-row";
      if (pct >= 95) row.classList.add("alert-crit");
      else if (pct >= threshold) row.classList.add("alert-warn");

      const secInfo = picked.secondary
        ? ` | ${picked.secondary.label}: ${calcPct(picked.secondary)}% usado`
        : "";
      row.title = `${sub.name} (${sub.planName || "Plan"}) · ${picked.win.label}: ${pct}% usado (${remPct}% restante) · Restablece en ${formatShortCountdown(picked.win.nextResetAt)}${secInfo}`;

      row.innerHTML = `
        <span class="ai-dot" style="background:${color};box-shadow:var(--meter-glow, 0 0 6px ${color})"></span>
        <span class="ai-compact-tag">${escapeHtml(ultraShortTagForSub(sub))}</span>
        <span class="ai-compact-bar">
          <span class="ai-compact-bar-fill" style="display:block;width:${pct}%;background:${color}"></span>
        </span>
        <span class="ai-compact-pct">${pct}%</span>
        <span class="ai-compact-reset">${picked.tag}·${resetText}</span>
      `;
      frag.appendChild(row);
    }
  } else {
    // Estilo 1: Tarjetas horizontales lado a lado
    for (const sub of subs.slice(0, 4)) {
      const picked = pickDockWindow(sub);
      const pct = calcPct(picked.win);
      const remPct = Math.max(0, 100 - pct);
      const resetText = formatShortCountdown(picked.win.nextResetAt);
      const threshold = sub.alertThresholdPct || 80;

      const pill = document.createElement("div");
      pill.className = "ai-pill-mini";
      if (pct >= 95) pill.classList.add("alert-crit");
      else if (pct >= threshold) pill.classList.add("alert-warn");

      const color =
        pct >= 95 ? "var(--meter-crit, #f87171)" : pct >= threshold ? "var(--meter-warn, #fbbf24)" :
          `var(--meter-ink, ${accentColor(sub.accentColor)})`;

      const secInfo = picked.secondary
        ? ` | ${picked.secondary.label}: ${calcPct(picked.secondary)}% usado`
        : "";
      pill.title = `${sub.name} · ${picked.win.label}: ${pct}% usado (${remPct}% restante)${secInfo}`;

      pill.innerHTML = `
        <div class="ai-pill-top">
          <span class="ai-pill-name">
            <span class="ai-dot" style="background:${color};box-shadow:var(--meter-glow, 0 0 8px ${color})"></span>
            ${escapeHtml(shortLabelForSub(sub))}
          </span>
          <span class="ai-pill-pct">${pct}%</span>
        </div>
        <div class="ai-mini-bar">
          <div class="ai-mini-bar-fill" style="width:${pct}%;background:${color}"></div>
        </div>
        <span class="ai-pill-reset">${picked.tag} · ↺ ${resetText}</span>
      `;
      frag.appendChild(pill);
    }
  }

  els.aiDocklet.replaceChildren(frag);
  syncHitRect();
}

// ==================== MOTOR DE MAGNIFICACIÓN PARABÓLICA (2 PASADAS ESTILO MACOS) ====================
let lastSyncMagTime = 0;
function animateMagnification(nowTs = 0) {
  if (state.config && !state.modalOpen) {
    const settings = state.config.settings;
    const baseSize = state.adaptiveIconSize || settings.iconSize || 50;
    const maxScale = state.adaptiveMaxScale || settings.magnification || 1.62;
    const radius = settings.magnificationRadius || 165;
    const pos = settings.position || "bottom";
    const isVertical = pos === "left" || pos === "right";
    const items = document.querySelectorAll(".dock-item");

    if (items.length > 0) {
      // Pasada 1 (SOLO LECTURA): evita layout thrashing al medir todos los centros antes de mutar estilos
      const centers = [];
      const activeMag = state.pointer.active && maxScale > 1.01;
      if (activeMag) {
        for (let i = 0; i < items.length; i += 1) {
          const r = items[i].getBoundingClientRect();
          centers.push(isVertical ? r.top + r.height * 0.5 : r.left + r.width * 0.5);
        }
      }

      const cursorCoord = isVertical ? state.pointer.y : state.pointer.x;
      let anyMoved = false;

      // Pasada 2 (SOLO ESCRITURA): solo escribe en el DOM cuando la escala realmente cambia (0% CPU en reposo)
      for (let i = 0; i < items.length; i += 1) {
        const el = items[i];
        const key = el.dataset.magKey || "";
        let targetScale = 1.0;

        if (activeMag) {
          const dist = Math.abs(cursorCoord - centers[i]);
          if (dist < radius) {
            const factor = (Math.cos((dist / radius) * Math.PI) + 1) * 0.5;
            targetScale = 1.0 + (maxScale - 1.0) * factor;
          }
        }

        const prev = state.currentScales.get(key) ?? 1.0;
        const next = prev + (targetScale - prev) * 0.22;
        const settled = Math.abs(next - targetScale) < 0.0015 ? targetScale : next;

        if (Math.abs(settled - prev) > 0.0006) {
          anyMoved = true;
          state.currentScales.set(key, settled);
          const px = (baseSize * settled).toFixed(1);
          el.style.width = `${px}px`;
          el.style.height = `${px}px`;

          // Elevación suave estilo macOS hacia el interior de la pantalla (sin interferir con .bouncing)
          if (!el.classList.contains("bouncing")) {
            const lift = maxScale > 1.02 ? ((settled - 1.0) / (maxScale - 1.0)) * 4.5 : 0;
            if (lift > 0.08) {
              if (pos === "bottom") el.style.transform = `translateY(${(-lift).toFixed(1)}px)`;
              else if (pos === "top") el.style.transform = `translateY(${lift.toFixed(1)}px)`;
              else if (pos === "left") el.style.transform = `translateX(${lift.toFixed(1)}px)`;
              else el.style.transform = `translateX(${(-lift).toFixed(1)}px)`;
            } else if (el.style.transform) {
              el.style.transform = "";
            }
          }
        }
      }

      if (anyMoved && nowTs - lastSyncMagTime > 110) {
        lastSyncMagTime = nowTs;
        syncHitRect();
      }
    }
  }

  requestAnimationFrame(animateMagnification);
}

// ==================== CLICK-THROUGH HIT RECT (NORMALIZADO 0..1 INMUNE A DPI) ====================
let hitRectScheduled = false;
function syncHitRect() {
  if (hitRectScheduled) return;
  hitRectScheduled = true;
  requestAnimationFrame(() => {
    hitRectScheduled = false;

    // No sobrescribir el rect visible mientras el dock está deslizado fuera de pantalla por Auto-Hide
    if (document.body.dataset.revealed === "false" && !state.modalOpen && !state.contextMenuOpen) {
      return;
    }

    const vw = Math.max(1, window.innerWidth);
    const vh = Math.max(1, window.innerHeight);
    const rect = els.dockShell.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const modalOpen = state.modalOpen || state.contextMenuOpen;

    let popoverRect = null;
    if (state.popover.open) {
      const pr = els.sessionsPopover.getBoundingClientRect();
      if (pr.width > 0 && pr.height > 0) {
        popoverRect = {
          x: pr.left / vw,
          y: pr.top / vh,
          width: pr.width / vw,
          height: pr.height / vh,
        };
      }
    }

    const normX = Math.max(0, (rect.left - 24) / vw);
    const normY = Math.max(0, (rect.top - 56) / vh);
    const normW = Math.min(1 - normX, (rect.width + 48) / vw);
    const normH = Math.min(1 - normY, (rect.height + 72) / vh);

    invokeCmd("update_hit_rect", {
      rect: {
        x: normX,
        y: normY,
        width: normW,
        height: normH,
      },
      popoverRect,
      modalOpen,
    });
  });
}

// ==================== SELECTOR VISUAL DE PACKS DE ICONOS (IA · APPS · PIXEL · MODERNO) ====================
function updateSelectedIconPreview() {
  const val = state.iconPicker.selected;
  document.getElementById("item-icon").value = val;

  if (!val) {
    els.iconSelectedThumb.innerHTML = "✨";
    els.iconSelectedName.textContent = "Automático (Icono de Windows)";
    return;
  }

  const resolved = resolveIconToken(val);
  if (!resolved) {
    els.iconSelectedThumb.innerHTML = "✨";
    els.iconSelectedName.textContent = val;
    return;
  }

  els.iconSelectedName.textContent = resolved.label || val;
  if (resolved.type === "img") {
    els.iconSelectedThumb.innerHTML = `<img src="${escapeHtml(resolved.content)}" alt="" />`;
  } else if (resolved.type === "remote-svg") {
    els.iconSelectedThumb.innerHTML = "";
    const img = document.createElement("img");
    img.src = resolved.url;
    img.alt = "";
    if (resolved.mono) img.className = "icon-mono-adaptive";
    img.onerror = () => {
      els.iconSelectedThumb.textContent = "✨";
    };
    els.iconSelectedThumb.appendChild(img);
  } else if (resolved.type === "pixel-font") {
    els.iconSelectedThumb.innerHTML = `<i class="hn ${escapeHtml(resolved.cls)}"></i>`;
  } else if (resolved.type === "svg") {
    els.iconSelectedThumb.innerHTML = resolved.content || "✨";
  } else {
    els.iconSelectedThumb.innerHTML = "✨";
  }
}

function renderIconPicker() {
  // 1. Pestañas de librería / estilo (IA Oficiales · Apps/Marcas · Pixel Art HN · Moderno)
  els.iconStyleTabs.innerHTML = "";
  for (const tab of ICON_STYLE_TABS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `icon-style-btn${state.iconPicker.style === tab.id ? " active" : ""}`;
    btn.textContent = tab.label;
    btn.addEventListener("click", () => {
      state.iconPicker.style = tab.id;
      state.iconPicker.category = "all";
      renderIconPicker();
    });
    els.iconStyleTabs.appendChild(btn);
  }

  // 2. Sub-categorías (para Dashboard Icons, Moderno y Apps/Marcas)
  const style = state.iconPicker.style;
  els.iconCatTabs.innerHTML = "";
  if (style === "dashboard" || style === "modern" || style === "brands") {
    const cats =
      style === "brands"
        ? ICON_CATEGORIES.filter((c) => c.id !== "ia")
        : ICON_CATEGORIES;
    els.iconCatTabs.hidden = false;
    for (const cat of cats) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `icon-cat-btn${state.iconPicker.category === cat.id ? " active" : ""}`;
      btn.textContent = cat.label;
      btn.addEventListener("click", () => {
        state.iconPicker.category = cat.id;
        renderIconPicker();
      });
      els.iconCatTabs.appendChild(btn);
    }
  } else {
    els.iconCatTabs.hidden = true;
  }

  // 3. Cuadrícula de iconos según el estilo activo
  els.iconPackGrid.innerHTML = "";
  const q = state.iconPicker.query.trim().toLowerCase();

  const selectToken = (token) => {
    state.iconPicker.selected = token;
    updateSelectedIconPreview();
    renderIconPicker();
  };

  // Opción "Auto (Win)" disponible si no hay búsqueda o coincide
  if (!q || "automatico windows auto".includes(q)) {
    const autoTile = document.createElement("button");
    autoTile.type = "button";
    autoTile.className = `icon-tile${state.iconPicker.selected === "" ? " selected" : ""}`;
    autoTile.title = "Extraer icono real del ejecutable o carpeta en Windows";
    autoTile.innerHTML = `
      <span style="font-size:20px;line-height:24px">✨</span>
      <span class="icon-tile-label">Auto (Win)</span>
    `;
    autoTile.addEventListener("click", () => selectToken(""));
    els.iconPackGrid.appendChild(autoTile);
  }

  if (style === "dashboard") {
    const localEntries = getLocalIconPackEntries();
    const localBySlug = new Map();
    for (const entry of localEntries) {
      const slug = (entry.dashSlug || entry.key || "").toLowerCase();
      if (slug && entry.colorDataUrl) localBySlug.set(slug, entry);
    }

    const shownSlugs = new Set();
    let matches = 0;

    // Primero mostrar los iconos ya descargados localmente para las apps de esta PC (si filtro es "all")
    if (state.iconPicker.category === "all") {
      for (const entry of localEntries) {
        const slug = (entry.dashSlug || entry.key || "").toLowerCase();
        if (!slug || !entry.colorDataUrl || shownSlugs.has(slug)) continue;
        const meta = DASHBOARD_ICONS.find((d) => d.slug === slug);
        const label = meta ? meta.label : formatDashboardSlugLabel(slug);
        const hay = `${label} ${slug} ${(entry.matchedApps || []).join(" ")} ${meta?.keywords || ""}`.toLowerCase();
        if (q && !hay.includes(q)) continue;
        shownSlugs.add(slug);
        matches += 1;
        const token = `dash:${slug}`;
        const tile = document.createElement("button");
        tile.type = "button";
        tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
        tile.title = `${label} · Guardado localmente para tus apps (dashboardicons.com)`;
        tile.innerHTML = `
          <span class="icon-tile-local-dot" title="Sincronizado localmente"></span>
          <img src="${escapeHtml(entry.colorDataUrl)}" alt="" />
          <span class="icon-tile-label">${escapeHtml(label)}</span>
        `;
        tile.addEventListener("click", () => selectToken(token));
        els.iconPackGrid.appendChild(tile);
      }
    }

    // Resto del catálogo curado verificado de dashboardicons.com
    for (const icon of DASHBOARD_ICONS) {
      if (shownSlugs.has(icon.slug)) continue;
      if (state.iconPicker.category !== "all" && icon.category !== state.iconPicker.category) {
        continue;
      }
      if (q && !`${icon.label} ${icon.keywords} ${icon.slug}`.toLowerCase().includes(q)) continue;
      shownSlugs.add(icon.slug);
      matches += 1;
      const token = icon.token || `dash:${icon.slug}`;
      const local = localBySlug.get(icon.slug);
      const src = local?.colorDataUrl || icon.url || getDashboardIconUrl(icon.slug, "color");
      const monoCls = !local && icon.mono ? ' class="icon-mono-adaptive"' : "";
      const tile = document.createElement("button");
      tile.type = "button";
      tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      tile.title = `${icon.label} (dashboardicons.com${local ? " · Local" : ""})`;
      tile.innerHTML = `
        ${local ? '<span class="icon-tile-local-dot" title="Sincronizado localmente"></span>' : ""}
        <img src="${escapeHtml(src)}"${monoCls} alt="" />
        <span class="icon-tile-label">${icon.label}</span>
      `;
      tile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(tile);
    }

    // Búsqueda libre por slug de dashboardicons.com si el usuario escribe una app específica
    // (se auto-oculta si el slug no existe en dashboardicons.com para jamás mostrar imagen de error)
    const cleanSlug = q.replace(/[^a-z0-9-]+/g, "-").replace(/^-+|-+$/g, "");
    if (cleanSlug.length >= 2 && !shownSlugs.has(cleanSlug) && matches < 3) {
      const token = `dash:${cleanSlug}`;
      const customTile = document.createElement("button");
      customTile.type = "button";
      customTile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      customTile.title = `Usar "${cleanSlug}" de dashboardicons.com`;
      const img = document.createElement("img");
      img.src = getDashboardIconUrl(cleanSlug, "color");
      img.alt = "";
      img.onerror = () => customTile.remove();
      const lbl = document.createElement("span");
      lbl.className = "icon-tile-label";
      lbl.textContent = cleanSlug;
      customTile.append(img, lbl);
      customTile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(customTile);
    }
  } else if (style === "ia-official") {
    for (const icon of LOBE_AI_ICONS) {
      if (q && !`${icon.label} ${icon.keywords} ${icon.slug}`.toLowerCase().includes(q)) continue;
      const token = `lobe:${icon.slug}`;
      const tile = document.createElement("button");
      tile.type = "button";
      tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      tile.title = `${icon.label} (Lobe Icons)`;
      const cls = icon.mono ? ' class="icon-mono-adaptive"' : "";
      tile.innerHTML = `
        <img src="${getLobeIconUrl(icon.slug)}"${cls} alt="" loading="lazy" />
        <span class="icon-tile-label">${icon.label}</span>
      `;
      tile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(tile);
    }
  } else if (style === "brands") {
    let matches = 0;
    for (const icon of BRAND_APP_ICONS) {
      if (state.iconPicker.category !== "all" && icon.category !== state.iconPicker.category) {
        continue;
      }
      if (q && !`${icon.label} ${icon.keywords} ${icon.slug}`.toLowerCase().includes(q)) continue;
      matches += 1;
      const token = `brand:${icon.slug}`;
      const tile = document.createElement("button");
      tile.type = "button";
      tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      tile.title = `${icon.label} (Simple Icons)`;
      const cls = icon.mono ? ' class="icon-mono-adaptive"' : "";
      tile.innerHTML = `
        <img src="${getSimpleIconUrl(icon.slug, icon.mono)}"${cls} alt="" loading="lazy" />
        <span class="icon-tile-label">${icon.label}</span>
      `;
      tile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(tile);
    }

    // Búsqueda libre en los 3,200+ logos de Simple Icons (auto-oculta si no existe)
    const cleanSlug = q.replace(/[^a-z0-9]/g, "");
    if (cleanSlug.length >= 2 && matches < 2) {
      const token = `brand:${cleanSlug}`;
      const customTile = document.createElement("button");
      customTile.type = "button";
      customTile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      customTile.title = `Probar "${cleanSlug}" desde Simple Icons`;
      const img = document.createElement("img");
      img.src = getSimpleIconUrl(cleanSlug, false);
      img.alt = "";
      img.onerror = () => customTile.remove();
      const lbl = document.createElement("span");
      lbl.className = "icon-tile-label";
      lbl.textContent = cleanSlug;
      customTile.append(img, lbl);
      customTile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(customTile);
    }
  } else if (style === "pixel") {
    for (const icon of PIXEL_HN_ICONS) {
      if (q && !`${icon.label} ${icon.keywords} ${icon.cls}`.toLowerCase().includes(q)) continue;
      const token = `hn:${icon.cls}`;
      const tile = document.createElement("button");
      tile.type = "button";
      tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      tile.title = `${icon.label} (HackerNoon Pixel)`;
      tile.innerHTML = `
        <i class="hn ${icon.cls}" aria-hidden="true"></i>
        <span class="icon-tile-label">${icon.label}</span>
      `;
      tile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(tile);
    }
  } else {
    for (const icon of ICON_PACK) {
      if (state.iconPicker.category !== "all" && icon.category !== state.iconPicker.category) {
        continue;
      }
      if (q && !`${icon.label} ${icon.keywords} ${icon.key}`.toLowerCase().includes(q)) continue;
      const token = `svg:${icon.key}`;
      const tile = document.createElement("button");
      tile.type = "button";
      tile.className = `icon-tile${state.iconPicker.selected === token ? " selected" : ""}`;
      tile.title = icon.label;
      tile.innerHTML = `
        ${icon.svg}
        <span class="icon-tile-label">${icon.label}</span>
      `;
      tile.addEventListener("click", () => selectToken(token));
      els.iconPackGrid.appendChild(tile);
    }
  }
}

// ==================== LISTADO RÁPIDO DE APPS INSTALADAS ====================
function switchItemModalTab(tab) {
  state.installedApps.activeTab = tab;
  const isInstalled = tab === "installed";
  els.tabInstalled.classList.toggle("active", isInstalled);
  els.tabManual.classList.toggle("active", !isInstalled);
  els.installedPane.hidden = !isInstalled;
  els.itemForm.hidden = isInstalled;
  if (isInstalled) {
    setTimeout(() => els.installedSearch.focus(), 30);
  }
}

function isAppAlreadyPinned(app) {
  if (!state.config) return false;
  const targetLow = (app.target || "").trim().toLowerCase();
  const nameLow = (app.name || "").trim().toLowerCase();
  return state.config.items.some((item) => {
    if (item.kind === "separator") return false;
    const itTarget = (item.target || "").trim().toLowerCase();
    const itName = (item.name || "").trim().toLowerCase();
    return (targetLow && itTarget === targetLow) || (nameLow && itName === nameLow);
  });
}

async function loadInstalledApps(forceRefresh = false) {
  if (state.installedApps.loading) return;
  if (state.installedApps.loaded && !forceRefresh) {
    renderInstalledApps();
    return;
  }

  state.installedApps.loading = true;
  els.installedList.innerHTML = `<div class="installed-empty">Escaneando aplicaciones instaladas en Windows…</div>`;
  try {
    const apps = await invokeCmd("list_installed_apps", { refresh: forceRefresh });
    state.installedApps.list = Array.isArray(apps) ? apps : [];
    state.installedApps.loaded = true;
    els.installedCountBadge.textContent = String(state.installedApps.list.length);
  } catch {
    state.installedApps.list = [];
  } finally {
    state.installedApps.loading = false;
    renderInstalledApps();
  }
}

function renderInstalledApps() {
  // Categorías
  els.installedCatTabs.innerHTML = "";
  for (const cat of ICON_CATEGORIES) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `icon-cat-btn${state.installedApps.category === cat.id ? " active" : ""}`;
    btn.textContent = cat.label;
    btn.addEventListener("click", () => {
      state.installedApps.category = cat.id;
      renderInstalledApps();
    });
    els.installedCatTabs.appendChild(btn);
  }

  const q = state.installedApps.query.trim().toLowerCase();
  const filtered = state.installedApps.list.filter((app) => {
    if (state.installedApps.category !== "all" && app.category !== state.installedApps.category) {
      return false;
    }
    if (q && !`${app.name} ${app.source} ${app.target}`.toLowerCase().includes(q)) {
      return false;
    }
    return true;
  });

  els.installedList.innerHTML = "";
  if (filtered.length === 0) {
    els.installedList.innerHTML = `<div class="installed-empty">No se encontraron aplicaciones que coincidan con "${escapeHtml(q || "este filtro")}".</div>`;
    return;
  }

  // Mostrar hasta 80 resultados por render para mantener respuesta instantánea
  const visible = filtered.slice(0, 80);

  for (const app of visible) {
    const already = isAppAlreadyPinned(app);
    const row = document.createElement("div");
    row.className = "installed-app-row";

    const iconBox = document.createElement("div");
    iconBox.className = "installed-app-icon";
    iconBox.style.background = `linear-gradient(145deg, ${colorForText(app.name)}, rgba(15,23,42,0.85))`;
    iconBox.textContent = (app.name || "A").slice(0, 2).toUpperCase();

    // Cargar icono real de Windows de forma perezosa y en caché
    const cacheKey = app.target.toLowerCase();
    if (state.iconDataCache.has(cacheKey)) {
      const cached = state.iconDataCache.get(cacheKey);
      if (cached) {
        iconBox.style.background = "";
        iconBox.innerHTML = `<img src="${escapeHtml(cached)}" alt="" />`;
      }
    } else if (app.target && !app.target.startsWith("ms-")) {
      invokeCmd("extract_icon", { path: app.target }).then((dataUrl) => {
        if (dataUrl) {
          state.iconDataCache.set(cacheKey, dataUrl);
          if (iconBox.isConnected) {
            iconBox.style.background = "";
            iconBox.innerHTML = `<img src="${escapeHtml(dataUrl)}" alt="" />`;
          }
        }
      });
    }

    const info = document.createElement("div");
    info.className = "installed-app-info";
    info.innerHTML = `
      <span class="installed-app-name" title="${escapeHtml(app.name)}">${escapeHtml(app.name)}</span>
      <span class="installed-app-source">${escapeHtml(app.source)}</span>
    `;

    const actions = document.createElement("div");
    actions.className = "installed-app-actions";

    const editBtn = document.createElement("button");
    editBtn.type = "button";
    editBtn.className = "btn btn-xs";
    editBtn.title = "Personalizar nombre o elegir icono SVG";
    editBtn.textContent = "✎";
    editBtn.addEventListener("click", () => {
      document.getElementById("item-id").value = "";
      document.getElementById("item-name").value = app.name;
      document.getElementById("item-kind").value = "app";
      document.getElementById("item-target").value = app.target;
      document.getElementById("item-args").value = app.args || "";
      state.iconPicker.selected = "";
      updateSelectedIconPreview();
      renderIconPicker();
      switchItemModalTab("manual");
    });

    if (already) {
      const chip = document.createElement("span");
      chip.className = "added-chip";
      chip.textContent = "En el Dock ✓";
      actions.append(chip);
    } else {
      const addBtn = document.createElement("button");
      addBtn.type = "button";
      addBtn.className = "btn btn-primary btn-xs";
      addBtn.textContent = "+ Añadir";
      addBtn.addEventListener("click", async () => {
        const items = [
          ...state.config.items,
          {
            id: `app-${Date.now()}-${Math.floor(Math.random() * 1000)}`,
            name: app.name,
            target: app.target,
            args: app.args || null,
            icon: null,
            kind: "app",
          },
        ];
        state.config = await invokeCmd("save_dock_items", { items });
        await renderDockItems();
        renderInstalledApps();
        showToast(`${app.name} añadida al Dock`);
      });
      actions.append(editBtn, addBtn);
    }

    row.append(iconBox, info, actions);
    els.installedList.appendChild(row);
  }
}

// ==================== MENÚ CONTEXTUAL ====================
function closeContextMenu() {
  els.contextMenu.classList.remove("open");
  state.contextMenuOpen = false;
  syncHitRect();
}

function showContextMenuAt(x, y, actions) {
  closeSessionsPopover();
  els.contextMenu.innerHTML = "";
  for (const act of actions) {
    if (act === "sep") {
      const sep = document.createElement("div");
      sep.className = "ctx-sep";
      els.contextMenu.appendChild(sep);
      continue;
    }
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `ctx-item${act.danger ? " danger" : ""}`;
    btn.textContent = act.label;
    btn.addEventListener("click", () => {
      closeContextMenu();
      act.onClick();
    });
    els.contextMenu.appendChild(btn);
  }

  els.contextMenu.classList.add("open");
  const mw = els.contextMenu.offsetWidth || 200;
  const mh = els.contextMenu.offsetHeight || 160;
  const pos = state.config?.settings?.position || "bottom";
  const left = Math.min(Math.max(8, x), window.innerWidth - mw - 8);
  const rawTop = pos === "top" ? y + 6 : y - mh - 6;
  const top = Math.min(Math.max(8, rawTop), window.innerHeight - mh - 8);
  els.contextMenu.style.left = `${left}px`;
  els.contextMenu.style.top = `${top}px`;
  state.contextMenuOpen = true;
  syncHitRect();
}

function openItemContextMenu(ev, item, runningMatches = []) {
  ev.preventDefault();
  ev.stopPropagation();
  const items = state.config.items;
  const idx = items.findIndex((i) => i.id === item.id);

  const actions = [];
  if (item.kind !== "separator") {
    actions.push({
      label: runningMatches.length > 0 ? `Abrir nueva instancia de ${item.name}` : `Abrir ${item.name}`,
      onClick: () => invokeCmd("launch_dock_item", { target: item.target, args: item.args || null }),
    });
    if (runningMatches.length > 0) {
      actions.push({
        label: `Cerrar todas las ventanas (${runningMatches.length})`,
        danger: true,
        onClick: async () => {
          for (const w of runningMatches) {
            await invokeCmd("close_window", { hwnd: w.hwnd });
          }
          setTimeout(pollSystemAndWindows, 200);
        },
      });
    }
    actions.push({
      label: "Editar acceso e icono SVG…",
      onClick: () => openItemModal(item),
    });
    actions.push("sep");
  }

  if (idx > 0) {
    actions.push({
      label: "Mover antes",
      onClick: async () => {
        const next = [...items];
        [next[idx - 1], next[idx]] = [next[idx], next[idx - 1]];
        state.config = await invokeCmd("save_dock_items", { items: next });
        await renderDockItems();
      },
    });
  }
  if (idx >= 0 && idx < items.length - 1) {
    actions.push({
      label: "Mover después",
      onClick: async () => {
        const next = [...items];
        [next[idx + 1], next[idx]] = [next[idx], next[idx + 1]];
        state.config = await invokeCmd("save_dock_items", { items: next });
        await renderDockItems();
      },
    });
  }

  actions.push("sep");
  actions.push({
    label: "Quitar del Dock",
    danger: true,
    onClick: async () => {
      const next = items.filter((i) => i.id !== item.id);
      state.config = await invokeCmd("save_dock_items", { items: next });
      await renderDockItems();
      showToast("Elemento quitado del Dock");
    },
  });

  showContextMenuAt(ev.clientX, ev.clientY, actions);
}

function openRunningContextMenu(ev, win, allWindows = [win]) {
  showContextMenuAt(ev.clientX, ev.clientY, [
    {
      label: "Enfocar / Minimizar",
      onClick: () => activateWindows([win], true),
    },
    ...(win.exePath ? [{
      label: "Abrir nueva instancia",
      onClick: () => invokeCmd("launch_dock_item", { target: win.exePath, args: null }),
    },
    {
      label: "Fijar esta app en el Dock",
      onClick: async () => {
        const items = [
          ...state.config.items,
          {
            id: `pin-${Date.now()}`,
            name: win.exeName.replace(/\.exe$/i, ""),
            target: win.exePath,
            args: null,
            icon: null,
            kind: "app",
          },
        ];
        state.config = await invokeCmd("save_dock_items", { items });
        await renderDockItems();
        showToast("Aplicación fijada al Dock");
      },
    }] : []),
    "sep",
    {
      label: allWindows.length > 1 ? `Cerrar ventanas (${allWindows.length})` : "Cerrar ventana",
      danger: true,
      onClick: async () => {
        for (const w of allWindows) {
          await invokeCmd("close_window", { hwnd: w.hwnd });
        }
        setTimeout(pollSystemAndWindows, 200);
      },
    },
  ]);
}

function waitAnimationFrame() {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}

function waitViewportForModalMode(expectFullscreen, prevHeight, prevWidth) {
  return new Promise((resolve) => {
    const start = performance.now();
    const check = () => {
      const h = window.innerHeight;
      const w = window.innerWidth;
      const changed = Math.abs(h - prevHeight) > 40 || Math.abs(w - prevWidth) > 40;
      const matches = expectFullscreen
        ? changed || (h >= screen.height * 0.72 && w >= screen.width * 0.72)
        : changed || h <= screen.height * 0.75 || w <= screen.width * 0.75;
      if (matches || performance.now() - start > 140) {
        requestAnimationFrame(() => resolve());
      } else {
        requestAnimationFrame(check);
      }
    };
    requestAnimationFrame(check);
  });
}

async function setModalOverlay(open) {
  state.modalOpen = open;
  if (open) {
    state.pointer.active = false;
  }

  const prevH = window.innerHeight;
  const prevW = window.innerWidth;

  // 1) Ocultar el framebuffer del dock 1 frame antes de redimensionar el HWND:
  //    evita que DirectComposition pinte el dock viejo en y=0 durante el cambio de tamaño.
  document.body.dataset.modalTransition = "true";
  await waitAnimationFrame();

  // 2) Cambiar tamaño y posición del HWND atómicamente vía Win32 SetWindowPos
  await invokeCmd("set_modal_overlay_mode", { active: open });

  // 3) Esperar a que WebView2 termine el layout del nuevo viewport antes de volver a pintar
  await waitViewportForModalMode(open, prevH, prevW);

  if (!open) {
    computeAdaptiveSizes();
  }
  delete document.body.dataset.modalTransition;
  syncHitRect();
  if (!open) {
    setTimeout(() => {
      computeAdaptiveSizes();
      syncHitRect();
    }, 180);
  }
}

// ==================== MODALES (AJUSTES Y ACCESOS) ====================
async function openSettingsModal() {
  closeSessionsPopover();
  const s = state.config.settings;
  state.savedIconSize = s.iconSize || 50;
  state.savedTheme = s.theme || "obsidian-glass";
  state.savedIconTheme = normalizeIconTheme(s.iconTheme || "original");
  state.savedCyberNeonColor = s.cyberNeonColor || "#22d3ee";
  document.getElementById("set-position").value = s.position;
  document.getElementById("set-theme").value = s.theme;
  if (els.setIconTheme) els.setIconTheme.value = state.savedIconTheme;
  els.setDockletTheme.value = s.dockletTheme || "follow-icons";
  updateIconPackStatusUi();
  els.cyberNeonPaletteRow.hidden = s.theme !== "cyber-neon";
  renderCyberNeonSwatches(state.savedCyberNeonColor);
  document.getElementById("set-icon-size").value = s.iconSize;
  document.getElementById("lbl-icon-size").textContent = s.iconSize;
  document.getElementById("set-mag").value = s.magnification;
  document.getElementById("lbl-mag").textContent = Number(s.magnification).toFixed(2);
  document.getElementById("set-opacity").value = Math.round((s.opacity ?? 0.8) * 100);
  document.getElementById("lbl-opacity").textContent = Math.round((s.opacity ?? 0.8) * 100);
  document.getElementById("set-edge-offset").value = s.edgeOffsetPx ?? 12;
  document.getElementById("lbl-edge-offset").textContent = s.edgeOffsetPx ?? 12;
  document.getElementById("set-window-grouping").value = s.windowGrouping || "stacked";
  document.getElementById("set-running-badge").checked = s.showRunningBadge !== false;
  document.getElementById("set-always-on-top").checked = s.alwaysOnTop !== false;
  document.getElementById("set-hide-taskbar").checked = Boolean(s.hideWindowsTaskbar);
  document.getElementById("set-autohide").checked = Boolean(s.autoHide);
  const delaySec = Math.max(0.3, Math.min(8.0, Number(s.autoHideDelayMs ?? 1200) / 1000));
  document.getElementById("set-autohide-delay").value = delaySec.toFixed(1);
  document.getElementById("lbl-autohide-delay").textContent = delaySec.toFixed(1);
  document.getElementById("set-reflections").checked = Boolean(s.showReflections);
  document.getElementById("set-running").checked = Boolean(s.showRunningApps);
  const mergeEl = document.getElementById("set-merge-pinned-running");
  if (mergeEl) mergeEl.checked = s.mergePinnedRunning !== false;
  document.getElementById("set-ai-style").value = s.aiDockletStyle || "compact-stack";
  document.getElementById("set-ai-docklet").checked = Boolean(s.showAiDocklet);
  document.getElementById("set-clock-docklet").checked = Boolean(s.showClockDocklet);
  document.getElementById("set-ram-docklet").checked = s.showRamDocklet !== false;
  document.getElementById("set-cpu-docklet").checked = s.showCpuDocklet !== false;
  document.getElementById("set-gpu-docklet").checked = s.showGpuDocklet !== false;
  document.getElementById("set-disk-docklet").checked = s.showDiskDocklet !== false;
  document.getElementById("set-power-plan-docklet").checked = Boolean(s.showPowerPlanDocklet);
  const showWeather = s.showWeatherDocklet !== false;
  document.getElementById("set-weather-docklet").checked = showWeather;
  document.getElementById("set-dev-ports-docklet").checked = s.showDevPortsDocklet !== false;
  document.getElementById("set-system-tray-bar").checked = s.showSystemTrayBar !== false;
  document.getElementById("set-weather-location").value = s.weatherLocation || "";
  document.getElementById("set-weather-unit").value = s.weatherUnit === "F" ? "F" : "C";
  document.getElementById("set-meteum-api-key").value = s.meteumApiKey || "";
  els.weatherConfigRow.hidden = !showWeather;
  els.weatherTestResult.hidden = true;

  state.draftSelectedDisks =
    Array.isArray(s.selectedDisks) && s.selectedDisks.length > 0
      ? [...s.selectedDisks]
      : ["C:"];
  els.diskSelectorRow.hidden = !(s.showDiskDocklet !== false);
  loadAvailableDisks();
  openPreferences(s);

  await setModalOverlay(true);
  els.settingsModal.classList.add("open");
}

async function loadDiagnosticLogs() {
  try {
    const snap = await invokeCmd("get_diagnostic_logs");
    if (!snap) return;
    els.diagTaskbarStatus.textContent = snap.taskbarSummary || "Estado no disponible";
    els.diagTaskbarStatus.title = snap.logPath || "";
    const lines = Array.isArray(snap.entries) ? snap.entries : [];
    els.diagLogsView.textContent =
      lines.length > 0 ? lines.join("\n") : `Sin eventos registrados aún.\nArchivo: ${snap.logPath || ""}`;
    els.diagLogsView.scrollTop = els.diagLogsView.scrollHeight;
  } catch (err) {
    els.diagLogsView.textContent = `Error cargando logs: ${err}`;
  }
}

async function closeSettingsModal(wasSaved = false) {
  cancelMouseCapture();
  if (wasSaved !== true && state.config?.settings) {
    if (typeof state.savedIconSize === "number") {
      state.config.settings.iconSize = state.savedIconSize;
    }
    if (state.savedTheme) {
      state.config.settings.theme = state.savedTheme;
    }
    const prevIconTheme = state.config.settings.iconTheme;
    if (state.savedIconTheme) {
      state.config.settings.iconTheme = state.savedIconTheme;
    }
    if (state.savedCyberNeonColor) {
      state.config.settings.cyberNeonColor = state.savedCyberNeonColor;
    }
    applySettingsToDom(state.config.settings);
    if (prevIconTheme !== state.config.settings.iconTheme) {
      await renderDockItems();
    }
    computeAdaptiveSizes();
    const px = state.adaptiveIconSize || state.config.settings.iconSize || 50;
    document.querySelectorAll(".dock-item").forEach((el) => {
      el.style.width = `${px}px`;
      el.style.height = `${px}px`;
      el.style.transform = "";
    });
  }
  els.settingsModal.classList.remove("open");
  await setModalOverlay(false);
}

// ==================== ENERGÍA Y DESCANSO AUTOMÁTICO ====================
function formatTimerSec(totalSeconds) {
  const s = Math.max(0, Math.floor(totalSeconds || 0));
  const hrs = Math.floor(s / 3600);
  const mins = Math.floor((s % 3600) / 60);
  const secs = s % 60;
  const pad = (n) => String(n).padStart(2, "0");
  if (hrs > 0) return `${hrs}:${pad(mins)}:${pad(secs)}`;
  return `${pad(mins)}:${pad(secs)}`;
}

function renderPowerTimerStatus(status) {
  if (status) {
    state.powerTimer = status;
  }
  const t = state.powerTimer;
  if (!t || !t.active) {
    els.btnPower.classList.remove("has-timer");
    els.powerMiniCountdown.hidden = true;
    els.powerMiniCountdown.textContent = "";
    els.powerTooltip.textContent = "Energía y descanso";
    els.drawerTimerDot.hidden = true;
    els.drawerTooltip.textContent = "Herramientas";
    els.powerActiveBanner.hidden = true;
    syncHitRect();
    return;
  }

  let rem = t.remainingSeconds;
  if (t.triggerAt) {
    const targetMs = Date.parse(t.triggerAt);
    if (!Number.isNaN(targetMs)) {
      rem = Math.max(0, Math.floor((targetMs - Date.now()) / 1000));
    }
  }

  const formatted = formatTimerSec(rem);
  els.btnPower.classList.add("has-timer");
  els.powerMiniCountdown.hidden = false;
  els.powerMiniCountdown.textContent = formatted;
  els.powerTooltip.textContent = `${t.label}${t.repeat ? " · Repetir" : ""} (${formatted})`;
  els.drawerTimerDot.hidden = false;
  els.drawerTooltip.textContent = `Herramientas · ⏱ ${formatted}`;

  els.powerActiveBanner.hidden = false;
  els.powerActiveTitle.textContent = `${t.label}${t.repeat ? " (recurrente)" : ""}`;
  els.powerActiveTime.textContent = formatted;
  syncHitRect();
}

function classifyPowerPlan(name) {
  const lower = (name || "").toLowerCase();
  if (
    lower.includes("alto") ||
    lower.includes("high") ||
    lower.includes("máximo") ||
    lower.includes("maximo") ||
    lower.includes("ultimate")
  ) {
    return { level: "performance", pct: 100, shortName: "Alto rend." };
  }
  if (
    lower.includes("ahorro") ||
    lower.includes("economiz") ||
    lower.includes("saver") ||
    lower.includes("bajo")
  ) {
    return { level: "saver", pct: 30, shortName: "Ahorro" };
  }
  return {
    level: "balanced",
    pct: 60,
    shortName: lower.includes("equilibr") || lower.includes("balanc")
      ? "Equilib."
      : (name || "Plan").slice(0, 10),
  };
}

function renderPowerPlans() {
  const plans = state.powerPlans || [];
  const activePlan = plans.find((p) => p.active);
  if (activePlan) {
    const info = classifyPowerPlan(activePlan.name);
    els.powerPlanDocklet.dataset.planLevel = info.level;
    els.powerBatteryFill.style.width = `${info.pct}%`;
    if (els.powerPlanShort) {
      els.powerPlanShort.textContent = activePlan.name || info.shortName;
    }
    if (els.powerPlanTooltip) {
      els.powerPlanTooltip.textContent = `${activePlan.name} (${info.pct}%)`;
    }
    els.powerPlanDocklet.title = `Plan de energía: ${activePlan.name} (${info.pct}%) · clic para ver o cambiar`;
    if (els.powerActivePlanBadge) {
      els.powerActivePlanBadge.dataset.planLevel = info.level;
      els.powerActivePlanBadge.textContent = `${activePlan.name} · ${info.pct}%`;
    }
  } else {
    els.powerPlanDocklet.dataset.planLevel = "balanced";
    els.powerBatteryFill.style.width = "60%";
    if (els.powerPlanShort) {
      els.powerPlanShort.textContent = "Equilib.";
    }
    if (els.powerPlanTooltip) {
      els.powerPlanTooltip.textContent = "Plan de energía (60%)";
    }
    if (els.powerActivePlanBadge) {
      els.powerActivePlanBadge.dataset.planLevel = "balanced";
      els.powerActivePlanBadge.textContent = "Equilibrado · 60%";
    }
  }

  els.powerPlansList.innerHTML = "";
  if (plans.length === 0) {
    els.powerPlansList.innerHTML = `<span style="font-size:11px;color:var(--text-muted)">No se detectaron planes de energía.</span>`;
    return;
  }

  for (const plan of plans) {
    const info = classifyPowerPlan(plan.name);
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `power-plan-btn${plan.active ? " active" : ""}`;
    btn.dataset.planLevel = info.level;
    btn.innerHTML = `
      <span class="battery-row" aria-hidden="true">
        <span class="battery-shell" style="width:20px;height:10px">
          <span class="battery-fill" style="width:${info.pct}%"></span>
        </span>
        <span class="battery-cap" style="height:5px"></span>
      </span>
      <span>${escapeHtml(plan.name)}</span>
      <span style="font-family:var(--font-mono);font-size:10px;opacity:0.8">${info.pct}%</span>
    `;
    btn.addEventListener("click", async () => {
      if (plan.active) return;
      try {
        const updated = await invokeCmd("set_power_plan", { guid: plan.guid });
        if (Array.isArray(updated)) {
          state.powerPlans = updated;
          renderPowerPlans();
        }
        showToast(`Plan de energía: ${plan.name} (${info.pct}%)`);
      } catch (err) {
        showToast(String(err));
      }
    });
    els.powerPlansList.appendChild(btn);
  }
  syncHitRect();
}

async function loadPowerPlans() {
  try {
    const plans = await invokeCmd("list_power_plans");
    if (Array.isArray(plans)) {
      state.powerPlans = plans;
      renderPowerPlans();
    }
  } catch {
    // ignorar si powercfg no está disponible
  }
}

async function openPowerModal() {
  closeSessionsPopover();
  const [status] = await Promise.allSettled([
    invokeCmd("get_power_timer_status"),
    loadPowerPlans(),
  ]);
  if (status.status === "fulfilled" && status.value) {
    renderPowerTimerStatus(status.value);
  }
  await setModalOverlay(true);
  els.powerModal.classList.add("open");
}

async function closePowerModal() {
  els.powerModal.classList.remove("open");
  await setModalOverlay(false);
}

// ==================== CLIMA EN VIVO (METEUM AI / CÓDIGO POSTAL O CIUDAD) ====================
function getWeatherSvg(code = "clear", isDay = true) {
  switch (code) {
    case "clear":
      if (!isDay) {
        return `<svg viewBox="0 0 24 24" fill="none">
          <path d="M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a6.8 6.8 0 0 0 11 11Z" fill="#93c5fd" stroke="#60a5fa" stroke-width="1.6" stroke-linejoin="round"/>
          <circle cx="17.5" cy="5.5" r="1" fill="#e0f2fe"/>
          <circle cx="20.5" cy="8.5" r="0.8" fill="#bae6fd"/>
        </svg>`;
      }
      return `<svg viewBox="0 0 24 24" fill="none">
        <circle cx="12" cy="12" r="4.6" fill="#fbbf24" stroke="#f59e0b" stroke-width="1.4"/>
        <path d="M12 2.2v2.3M12 19.5v2.3M4.9 4.9l1.6 1.6M17.5 17.5l1.6 1.6M2.2 12h2.3M19.5 12h2.3M4.9 19.1l1.6-1.6M17.5 6.5l1.6-1.6" stroke="#fcd34d" stroke-width="2" stroke-linecap="round"/>
      </svg>`;
    case "partly-cloudy":
      return `<svg viewBox="0 0 24 24" fill="none">
        ${
          isDay
            ? `<circle cx="9" cy="9" r="3.4" fill="#fbbf24"/>
               <path d="M9 3v1.5M4.5 9H3M5.3 5.3l1.1 1.1M12.7 5.3l-1.1 1.1" stroke="#fcd34d" stroke-width="1.6" stroke-linecap="round"/>`
            : `<path d="M12.2 6.8a4.2 4.2 0 1 1-4.8-3.4 3.4 3.4 0 0 0 4.8 3.4Z" fill="#93c5fd"/>`
        }
        <path d="M17.5 19H8.5a4 4 0 0 1-.5-7.97 4.6 4.6 0 0 1 8.85 1.17 3.4 3.4 0 0 1 .65 6.8Z" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.2"/>
      </svg>`;
    case "cloudy":
      return `<svg viewBox="0 0 24 24" fill="none">
        <path d="M18 18.5H7.2a4.2 4.2 0 0 1-.4-8.38 5.2 5.2 0 0 1 10.02 1.38A3.5 3.5 0 0 1 18 18.5Z" fill="#cbd5e1" stroke="#94a3b8" stroke-width="1.3"/>
      </svg>`;
    case "fog":
      return `<svg viewBox="0 0 24 24" fill="none">
        <path d="M17.5 14H7.5a3.5 3.5 0 0 1-.3-6.98 4.4 4.4 0 0 1 8.45 1.13A2.9 2.9 0 0 1 17.5 14Z" fill="#cbd5e1"/>
        <path d="M4 17h16M6 20h12" stroke="#94a3b8" stroke-width="2" stroke-linecap="round"/>
      </svg>`;
    case "drizzle":
    case "rain":
      return `<svg viewBox="0 0 24 24" fill="none">
        <path d="M17.8 14.5H7.2a3.7 3.7 0 0 1-.35-7.38 4.7 4.7 0 0 1 9.05 1.23A3.1 3.1 0 0 1 17.8 14.5Z" fill="#cbd5e1" stroke="#94a3b8" stroke-width="1.2"/>
        <path d="M8.5 17.2l-1 3.2M12.5 17.2l-1 3.2M16.5 17.2l-1 3.2" stroke="#38bdf8" stroke-width="2" stroke-linecap="round"/>
      </svg>`;
    case "snow":
      return `<svg viewBox="0 0 24 24" fill="none">
        <path d="M17.8 14.2H7.2a3.7 3.7 0 0 1-.35-7.38 4.7 4.7 0 0 1 9.05 1.23A3.1 3.1 0 0 1 17.8 14.2Z" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.2"/>
        <circle cx="8.5" cy="18.2" r="1.3" fill="#bae6fd"/>
        <circle cx="12.5" cy="19.5" r="1.3" fill="#e0f2fe"/>
        <circle cx="16.2" cy="18" r="1.3" fill="#bae6fd"/>
      </svg>`;
    case "storm":
      return `<svg viewBox="0 0 24 24" fill="none">
        <path d="M17.8 13.8H7.2a3.6 3.6 0 0 1-.35-7.18 4.6 4.6 0 0 1 8.85 1.2A3 3 0 0 1 17.8 13.8Z" fill="#94a3b8" stroke="#64748b" stroke-width="1.2"/>
        <polygon points="13 13 9.2 18.2 12.2 18.2 11 22.5 15.5 16.5 12.6 16.5 13 13" fill="#fbbf24"/>
      </svg>`;
    default:
      return `<svg viewBox="0 0 24 24" fill="none">
        <circle cx="12" cy="12" r="4.5" fill="#fbbf24"/>
      </svg>`;
  }
}

function formatTemp(tempC, unit = "C") {
  if (typeof tempC !== "number" || Number.isNaN(tempC)) return "--°";
  const val = unit === "F" ? (tempC * 9) / 5 + 32 : tempC;
  return `${Math.round(val)}°${unit === "F" ? "F" : "C"}`;
}

function formatTempShort(tempC, unit = "C") {
  if (typeof tempC !== "number" || Number.isNaN(tempC)) return "--°";
  const val = unit === "F" ? (tempC * 9) / 5 + 32 : tempC;
  return `${Math.round(val)}°`;
}

function renderWeatherDocklet() {
  const s = state.config?.settings;
  const unit = s?.weatherUnit === "F" ? "F" : "C";
  const w = state.weather;

  if (!w) {
    els.weatherIconSlot.innerHTML = getWeatherSvg("partly-cloudy", true);
    els.weatherTemp.textContent = s?.weatherLocation ? "…" : "Clima";
    els.weatherCity.textContent = s?.weatherLocation
      ? s.weatherLocation.slice(0, 14)
      : "Configurar";
    els.weatherDocklet.title = s?.weatherLocation
      ? `Cargando clima para ${s.weatherLocation}… (clic para ver o editar)`
      : "Haz clic para ingresar tu código postal o ciudad";
    return;
  }

  const shortCity = (w.locationName || w.query || "").split(",")[0].trim();
  els.weatherIconSlot.innerHTML = getWeatherSvg(w.conditionCode, w.isDay);
  els.weatherTemp.textContent = formatTemp(w.tempC, unit);
  els.weatherCity.textContent = shortCity || "Clima";
  els.weatherDocklet.title = `${w.locationName} · ${formatTemp(w.tempC, unit)} (${w.conditionLabel}) · Sensación ${formatTemp(w.feelsLikeC, unit)} · Humedad ${w.humidityPct}% · Fuente: ${w.provider}`;
  syncHitRect();
}

function renderWeatherModal() {
  const s = state.config?.settings;
  const unit = s?.weatherUnit === "F" ? "F" : "C";
  const w = state.weather;

  if (!w) {
    els.weatherModalIcon.innerHTML = getWeatherSvg("partly-cloudy", true);
    els.weatherModalTemp.textContent = "--°";
    els.weatherModalProvider.textContent = s?.meteumApiKey ? "Meteum AI" : "Clima en vivo";
    els.weatherModalCity.textContent = s?.weatherLocation
      ? `Sin datos aún para "${s.weatherLocation}"`
      : "Configura tu ubicación abajo";
    els.weatherModalDesc.textContent =
      "Ingresa tu código postal (ej. 15074, 28001) o el nombre de tu ciudad.";
    els.weatherStatsGrid.hidden = true;
    return;
  }

  els.weatherModalIcon.innerHTML = getWeatherSvg(w.conditionCode, w.isDay);
  els.weatherModalTemp.textContent = formatTemp(w.tempC, unit);
  els.weatherModalProvider.textContent = w.provider || "Clima";
  els.weatherModalCity.textContent = w.locationName || w.query;
  els.weatherModalDesc.textContent = `${w.conditionLabel}${
    w.precipProbPct != null ? ` · Lluvia ${w.precipProbPct}%` : ""
  }`;
  els.weatherStatFeels.textContent = formatTemp(w.feelsLikeC, unit);
  els.weatherStatHumidity.textContent = `${w.humidityPct}%`;
  els.weatherStatWind.textContent = `${Math.round(w.windKmh)} km/h`;
  els.weatherStatMinMax.textContent =
    w.tempMinC != null && w.tempMaxC != null
      ? `${formatTempShort(w.tempMinC, unit)} / ${formatTempShort(w.tempMaxC, unit)}`
      : "--";
  els.weatherStatsGrid.hidden = false;
}

async function loadWeather(force = false) {
  const s = state.config?.settings;
  if (!s || s.showWeatherDocklet === false) return null;
  const loc = (s.weatherLocation || "").trim();
  if (!loc) {
    state.weather = null;
    renderWeatherDocklet();
    renderWeatherModal();
    return null;
  }
  if (state.weatherLoading) return state.weather;
  state.weatherLoading = true;
  try {
    const snap = await invokeCmd("get_weather", {
      location: loc,
      unit: s.weatherUnit || "C",
      meteumApiKey: s.meteumApiKey || "",
      force,
    });
    if (snap) {
      state.weather = snap;
      state.weatherLastFetchedAt = Date.now();
      renderWeatherDocklet();
      renderWeatherModal();
    }
    return snap;
  } catch (err) {
    if (!state.weather) {
      renderWeatherDocklet();
    }
    if (force) showToast(String(err));
    return null;
  } finally {
    state.weatherLoading = false;
  }
}

async function openWeatherModal() {
  closeSessionsPopover();
  const s = state.config?.settings || {};
  document.getElementById("quick-weather-location").value = s.weatherLocation || "";
  document.getElementById("quick-weather-unit").value = s.weatherUnit === "F" ? "F" : "C";
  document.getElementById("quick-meteum-key").value = s.meteumApiKey || "";
  renderWeatherModal();
  await setModalOverlay(true);
  els.weatherModal.classList.add("open");
  if ((s.weatherLocation || "").trim() && Date.now() - state.weatherLastFetchedAt > 5 * 60 * 1000) {
    loadWeather(false);
  }
}

async function closeWeatherModal() {
  els.weatherModal.classList.remove("open");
  await setModalOverlay(false);
}

// ==================== PUERTOS Y SERVIDORES DEV ACTIVOS ====================
function renderDevPortsDocklet() {
  if (!els.devPortsDocklet) return;
  const list = state.devPorts || [];
  const devOnly = list.filter((p) => p.isDev);
  const count = devOnly.length;
  els.devPortsDocklet.dataset.hasActive = String(count > 0);

  if (count === 0) {
    els.devPortsPreview.textContent = "Terminales";
    els.devPortsDocklet.title = "Sin servidores dev activos (clic para revisar puertos)";
  } else {
    els.devPortsPreview.textContent =
      count >= 10
        ? "+9 Terminales"
        : count === 1
        ? "1 Terminal"
        : `${count} Terminales`;
    const summary = devOnly
      .slice(0, 6)
      .map((p) => `:${p.port} (${p.commandHint || p.processName}${p.parentName ? ` · ${p.parentName}` : ""})`)
      .join("\n");
    els.devPortsDocklet.title = `Terminales / servidores activos (${count}):\n${summary}\n\nClic para abrir o detener`;
  }
}

function renderDevPortsModal() {
  if (!els.devPortsList) return;
  const q = (state.devPortsQuery || "").trim().toLowerCase();
  const list = (state.devPorts || []).filter((p) => {
    if (!state.devPortsIncludeAll && !p.isDev) return false;
    if (!q) return true;
    return (
      String(p.port).includes(q) ||
      (p.processName || "").toLowerCase().includes(q) ||
      (p.parentName || "").toLowerCase().includes(q) ||
      (p.commandHint || "").toLowerCase().includes(q) ||
      String(p.pid).includes(q)
    );
  });

  els.devPortsModalBadge.textContent = `${list.length} ${list.length === 1 ? "activo" : "activos"}`;
  els.tabPortsDev.classList.toggle("active", !state.devPortsIncludeAll);
  els.tabPortsAll.classList.toggle("active", state.devPortsIncludeAll);

  const frag = document.createDocumentFragment();
  if (list.length === 0) {
    const empty = document.createElement("div");
    empty.className = "dev-ports-empty";
    empty.textContent = state.devPortsIncludeAll
      ? "No hay puertos TCP en escucha que coincidan con el filtro."
      : "No se detectan servidores dev activos (npm run dev, Vite, Next.js, Python, etc.).";
    frag.appendChild(empty);
    els.devPortsList.replaceChildren(frag);
    return;
  }

  for (const item of list) {
    const row = document.createElement("div");
    row.className = `dev-port-row${item.isDev ? " is-dev" : ""}`;

    const left = document.createElement("div");
    left.className = "dev-port-left";

    const portChip = document.createElement("span");
    portChip.className = "dev-port-chip";
    portChip.textContent = `:${item.port}`;

    const meta = document.createElement("div");
    meta.className = "dev-port-meta";

    const titleLine = document.createElement("div");
    titleLine.className = "dev-port-title-line";

    const proc = document.createElement("span");
    proc.className = "dev-port-proc";
    proc.textContent = item.commandHint || item.processName;
    titleLine.appendChild(proc);

    if (item.parentName) {
      const ide = document.createElement("span");
      ide.className = "dev-port-ide-tag";
      ide.textContent = item.parentName;
      titleLine.appendChild(ide);
    }

    const sub = document.createElement("div");
    sub.className = "dev-port-sub";
    sub.textContent = `${item.processName} · PID ${item.pid} · ${item.localAddr} (${item.protocol})`;
    sub.title = item.exePath || item.url;

    meta.append(titleLine, sub);
    left.append(portChip, meta);

    const actions = document.createElement("div");
    actions.className = "dev-port-actions";

    const openBtn = document.createElement("button");
    openBtn.type = "button";
    openBtn.className = "btn btn-xs";
    openBtn.textContent = "🌐 Abrir";
    openBtn.title = `Abrir ${item.url}`;
    openBtn.addEventListener("click", async () => {
      try {
        await invokeCmd("launch_dock_item", { target: item.url, args: null });
      } catch (err) {
        showToast(String(err));
      }
    });

    const copyBtn = document.createElement("button");
    copyBtn.type = "button";
    copyBtn.className = "btn btn-xs";
    copyBtn.textContent = "📋";
    copyBtn.title = `Copiar ${item.url}`;
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(item.url);
        showToast(`Copiado: ${item.url}`);
      } catch {
        showToast(item.url);
      }
    });

    const killBtn = document.createElement("button");
    killBtn.type = "button";
    killBtn.className = "btn btn-danger btn-xs";
    killBtn.textContent = "⏹ Detener";
    killBtn.title = `Detener proceso PID ${item.pid} (${item.processName})`;
    killBtn.addEventListener("click", async () => {
      killBtn.disabled = true;
      try {
        await invokeCmd("kill_dev_port", { pid: item.pid });
        showToast(`Proceso :${item.port} (${item.processName}) detenido`);
        setTimeout(() => refreshDevPorts(state.devPortsIncludeAll), 220);
      } catch (err) {
        killBtn.disabled = false;
        showToast(String(err));
      }
    });

    actions.append(openBtn, copyBtn, killBtn);
    row.append(left, actions);
    frag.appendChild(row);
  }

  els.devPortsList.replaceChildren(frag);
}

async function refreshDevPorts(includeAll = false) {
  if (state.config?.settings?.showDevPortsDocklet === false && !els.devPortsModal.classList.contains("open")) {
    return;
  }
  try {
    const list = await invokeCmd("list_dev_ports", { includeAll });
    if (Array.isArray(list)) {
      state.devPorts = list;
      renderDevPortsDocklet();
      if (els.devPortsModal.classList.contains("open")) {
        renderDevPortsModal();
      }
    }
  } catch {
    // ignorar en caso transitorio
  }
}

async function openDevPortsModal() {
  closeSessionsPopover();
  state.devPortsQuery = "";
  if (els.devPortsSearch) els.devPortsSearch.value = "";
  await refreshDevPorts(state.devPortsIncludeAll);
  renderDevPortsModal();
  await setModalOverlay(true);
  els.devPortsModal.classList.add("open");
}

async function closeDevPortsModal() {
  els.devPortsModal.classList.remove("open");
  await setModalOverlay(false);
}

// ==================== FILA INFERIOR ULTRA FINA: BANDEJA E ICONOS DEL SISTEMA ====================
async function renderSystemTrayStrip(snapshot) {
  if (!snapshot || !els.systemTrayApps) return;
  const apps = Array.isArray(snapshot.apps) ? snapshot.apps : [];
  const online = snapshot.networkOnline !== false;

  if (els.trayNetBtn) {
    els.trayNetBtn.dataset.online = String(online);
    els.trayNetBtn.title = online
      ? "Red conectada (clic para abrir ajustes de red)"
      : "Sin conexión a Internet (clic para abrir ajustes de red)";
  }

  const sig = apps.map((a) => `${a.id}:${a.pid}:${a.exePath}`).join("|");
  if (sig === state.lastTraySignature) {
    return;
  }
  state.lastTraySignature = sig;

  const frag = document.createDocumentFragment();
  for (const app of apps) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "tray-app-btn";
    btn.title = `${app.tooltip || app.name} · clic izq: abrir · clic der: menú nativo`;
    btn.setAttribute("aria-label", app.name);

    let dataUrl = null;
    if (app.exePath) {
      const key = app.exePath.toLowerCase();
      if (state.iconDataCache.has(key)) {
        dataUrl = state.iconDataCache.get(key);
      } else {
        try {
          dataUrl = await invokeCmd("extract_icon", { path: app.exePath });
          if (dataUrl) state.iconDataCache.set(key, dataUrl);
        } catch {
          // no cachear fallo transitorio
        }
      }
    }

    if (dataUrl) {
      const img = document.createElement("img");
      img.src = dataUrl;
      img.alt = app.name;
      btn.appendChild(img);
    } else {
      const letter = document.createElement("span");
      letter.className = "tray-app-letter";
      letter.textContent = (app.name || "A").slice(0, 1).toUpperCase();
      btn.appendChild(letter);
    }

    btn.addEventListener("click", async () => {
      try {
        await invokeCmd("interact_tray_app", {
          name: app.name,
          tooltip: app.tooltip || app.name,
          exeName: app.exeName || "",
          pid: app.pid,
          exePath: app.exePath || "",
          rightClick: false,
        });
      } catch (err) {
        showToast(String(err));
      }
    });

    btn.addEventListener("contextmenu", async (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      try {
        const handled = await invokeCmd("interact_tray_app", {
          name: app.name,
          tooltip: app.tooltip || app.name,
          exeName: app.exeName || "",
          pid: app.pid,
          exePath: app.exePath || "",
          rightClick: true,
        });
        if (!handled) {
          showContextMenuAt(ev.clientX, ev.clientY, [
            {
              label: `Abrir ${app.name}`,
              onClick: () =>
                invokeCmd("activate_tray_app", {
                  pid: app.pid,
                  exePath: app.exePath || "",
                }),
            },
            {
              label: "Abrir iconos ocultos de Windows (▲)",
              onClick: () => invokeCmd("run_system_tray_action", { action: "windows-tray" }),
            },
            "sep",
            {
              label: `Cerrar ${app.name}`,
              danger: true,
              onClick: async () => {
                try {
                  await invokeCmd("kill_dev_port", { pid: app.pid });
                  showToast(`${app.name} cerrado`);
                  setTimeout(refreshSystemTray, 450);
                } catch (err) {
                  showToast(String(err));
                }
              },
            },
          ]);
        }
      } catch (err) {
        showToast(String(err));
      }
    });

    frag.appendChild(btn);
  }

  els.systemTrayApps.replaceChildren(frag);
  els.systemTraySep.hidden = apps.length === 0;
  syncHitRect();
}

async function refreshSystemTray() {
  if (state.config?.settings?.showSystemTrayBar === false) return;
  try {
    const snap = await invokeCmd("list_system_tray_items");
    if (snap) {
      state.systemTray = snap;
      await renderSystemTrayStrip(snap);
    }
  } catch {
    // ignorar error transitorio
  }
}

async function openItemModal(existing = null) {
  closeSessionsPopover();
  document.getElementById("item-modal-title").textContent = existing
    ? `Editar "${existing.name}"`
    : "Agregar acceso al Dock";
  document.getElementById("item-id").value = existing ? existing.id : "";
  document.getElementById("item-name").value = existing ? existing.name : "";
  document.getElementById("item-kind").value = existing ? existing.kind : "app";
  document.getElementById("item-target").value = existing ? existing.target : "";
  document.getElementById("item-args").value = existing?.args || "";

  state.iconPicker.selected = existing?.icon || "";
  if (state.iconPicker.selected.startsWith("dash:")) state.iconPicker.style = "dashboard";
  else if (state.iconPicker.selected.startsWith("hn:")) state.iconPicker.style = "pixel";
  else if (state.iconPicker.selected.startsWith("brand:")) state.iconPicker.style = "brands";
  else if (state.iconPicker.selected.startsWith("svg:")) state.iconPicker.style = "modern";
  else if (state.iconPicker.selected.startsWith("lobe:")) state.iconPicker.style = "ia-official";
  else state.iconPicker.style = "dashboard";
  state.iconPicker.category = "all";
  state.iconPicker.query = "";
  els.iconSearch.value = "";
  updateSelectedIconPreview();
  renderIconPicker();

  els.itemModalTabs.hidden = Boolean(existing);
  if (existing) {
    switchItemModalTab("manual");
  } else {
    state.installedApps.query = "";
    state.installedApps.category = "all";
    els.installedSearch.value = "";
    switchItemModalTab("installed");
    loadInstalledApps(false);
  }

  await setModalOverlay(true);
  els.itemModal.classList.add("open");
}

async function closeItemModal() {
  els.itemModal.classList.remove("open");
  await setModalOverlay(false);
}

// ==================== RELOJ Y MÉTRICAS DEL SISTEMA ====================
function updateClock() {
  const now = new Date();
  els.clockTime.textContent = now.toLocaleTimeString("es-ES", {
    hour: "2-digit",
    minute: "2-digit",
  });
  els.clockDate.textContent = now.toLocaleDateString("es-ES", {
    weekday: "short",
    day: "2-digit",
    month: "short",
  });
}

const DISK_SVG_ICON = `
  <svg class="hw-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <rect x="3" y="5" width="18" height="14" rx="3" />
    <line x1="7" y1="15" x2="12" y2="15" />
    <circle cx="17" cy="15" r="1" fill="currentColor" />
  </svg>
`;

function renderSelectedDisksInDock(selectedList, visible = true) {
  if (!els.hwDisks) return;
  els.hwDisks.innerHTML = "";
  if (!visible) return;

  const all = state.availableDisks || [];
  const chosen =
    Array.isArray(selectedList) && selectedList.length > 0
      ? selectedList.map((d) => d.toUpperCase())
      : all.length > 0
      ? [all[0].drive.toUpperCase()]
      : ["C:"];

  const toShow = chosen
    .map((drv) => all.find((d) => d.drive.toUpperCase() === drv) || { drive: drv, usedPct: null, freeGb: 0, totalGb: 0 })
    .slice(0, 6);

  for (const d of toShow) {
    const cell = document.createElement("div");
    cell.className = "hw-metric";
    const hasData = typeof d.usedPct === "number";
    const pct = hasData ? Math.max(0, Math.min(100, Math.round(d.usedPct))) : 0;
    const barColor =
      pct >= 90 ? "var(--meter-crit, #f87171)" : pct >= 75 ? "var(--meter-warn, #fbbf24)" : "var(--ram-bar-color)";
    const valColor =
      pct >= 90 ? "var(--meter-crit, #f87171)" : pct >= 75 ? "var(--meter-warn, #fbbf24)" : "var(--ram-val-color)";

    cell.title = hasData
      ? `Disco ${d.drive} · ${d.freeGb} GB libres de ${d.totalGb} GB (${pct}% usado)`
      : `Disco ${d.drive}`;

    cell.innerHTML = `
      <div class="hw-head">
        ${DISK_SVG_ICON}
        <span class="hw-label">${escapeHtml(d.drive)}</span>
      </div>
      <span class="hw-val" style="color:${hasData ? valColor : "var(--ram-val-color)"}">${hasData ? `${pct}%` : "--"}</span>
      <div class="hw-bar">
        <div class="hw-bar-fill" style="width:${hasData ? pct : 0}%;background:${barColor}"></div>
      </div>
    `;
    els.hwDisks.appendChild(cell);
  }
}

function renderDiskSelectorChips() {
  if (!els.diskChipsList) return;
  els.diskChipsList.innerHTML = "";
  const disks = state.availableDisks || [];

  if (disks.length === 0) {
    els.diskChipsList.innerHTML = `<span style="font-size:11px;color:var(--text-muted)">No se detectaron discos disponibles.</span>`;
    return;
  }

  for (const d of disks) {
    const drv = d.drive.toUpperCase();
    const selected = state.draftSelectedDisks.some((x) => x.toUpperCase() === drv);
    const chip = document.createElement("button");
    chip.type = "button";
    chip.className = `disk-chip${selected ? " selected" : ""}`;
    chip.innerHTML = `
      <span class="disk-chip-drive">${escapeHtml(drv)}</span>
      <span class="disk-chip-free">${d.freeGb} GB libres</span>
    `;
    chip.addEventListener("click", () => {
      if (selected) {
        if (state.draftSelectedDisks.length <= 1) {
          showToast("Deja al menos un disco seleccionado");
          return;
        }
        state.draftSelectedDisks = state.draftSelectedDisks.filter(
          (x) => x.toUpperCase() !== drv
        );
      } else {
        state.draftSelectedDisks = [...state.draftSelectedDisks, drv];
      }
      renderDiskSelectorChips();
      renderSelectedDisksInDock(
        state.draftSelectedDisks,
        document.getElementById("set-disk-docklet").checked
      );
      syncHitRect();
    });
    els.diskChipsList.appendChild(chip);
  }
}

async function loadAvailableDisks() {
  try {
    const list = await invokeCmd("list_available_disks");
    if (Array.isArray(list) && list.length > 0) {
      state.availableDisks = list;
      renderDiskSelectorChips();
      const showDisk = state.modalOpen
        ? document.getElementById("set-disk-docklet").checked
        : state.config?.settings?.showDiskDocklet !== false;
      const sel = state.modalOpen
        ? state.draftSelectedDisks
        : state.config?.settings?.selectedDisks;
      renderSelectedDisksInDock(sel, showDisk);
    }
  } catch {
    // ignorar en caso transitorio
  }
}

function updateHwBar(valEl, fillEl, pct) {
  if (!valEl || !fillEl) return;
  if (pct === null || pct === undefined || Number.isNaN(pct)) {
    valEl.textContent = "--";
    valEl.style.color = "var(--ram-val-color)";
    fillEl.style.width = "0%";
    fillEl.style.background = "var(--ram-bar-color)";
    return;
  }
  const clamped = Math.max(0, Math.min(100, Math.round(pct)));
  const barColor =
    clamped >= 90 ? "var(--meter-crit, #f87171)" : clamped >= 75 ? "var(--meter-warn, #fbbf24)" : "var(--ram-bar-color)";
  const valColor =
    clamped >= 90 ? "var(--meter-crit, #f87171)" : clamped >= 75 ? "var(--meter-warn, #fbbf24)" : "var(--ram-val-color)";
  valEl.textContent = `${clamped}%`;
  valEl.style.color = valColor;
  fillEl.style.width = `${clamped}%`;
  fillEl.style.background = barColor;
}

async function pollSystemAndWindows(forceRender = false) {
  const showPorts = state.config?.settings?.showDevPortsDocklet !== false;
  const wantTray =
    state.config?.settings?.showSystemTrayBar !== false &&
    state.trayPollCounter % 2 === 0;
  state.trayPollCounter = (state.trayPollCounter + 1) % 1000;

  const [winsRes, metricsRes, portsRes, trayRes] = await Promise.allSettled([
    invokeCmd("get_running_windows"),
    invokeCmd("get_system_metrics"),
    showPorts
      ? invokeCmd("list_dev_ports", { includeAll: false })
      : Promise.resolve(null),
    wantTray ? invokeCmd("list_system_tray_items") : Promise.resolve(null),
  ]);

  if (portsRes.status === "fulfilled" && Array.isArray(portsRes.value)) {
    if (!els.devPortsModal.classList.contains("open")) {
      state.devPorts = portsRes.value;
      renderDevPortsDocklet();
    }
  }
  if (trayRes.status === "fulfilled" && trayRes.value) {
    state.systemTray = trayRes.value;
    renderSystemTrayStrip(trayRes.value);
  }

  if (winsRes.status === "fulfilled" && Array.isArray(winsRes.value)) {
    state.runningWindows = winsRes.value;
    const nextSig = makeWindowsSignature(winsRes.value);
    const shouldRender =
      forceRender || nextSig !== state.lastWindowsSignature || state.hasMissingIcons;
    if (shouldRender && !state.popover.open && !state.draggedItemId) {
      const committed = await renderDockItems();
      // Actualizar la firma SOLO si este render se confirmó realmente en el DOM (evita iconos faltantes)
      if (committed) {
        state.lastWindowsSignature = nextSig;
      }
    }
  }

  if (metricsRes.status === "fulfilled" && metricsRes.value) {
    const m = metricsRes.value;
    const ramPct = Number(m.memoryLoadPct) || 0;
    updateHwBar(els.ramVal, els.ramBarFill, ramPct);
    els.hwRam.title = `RAM: ${m.usedGb} GB / ${m.totalGb} GB (${ramPct}%)`;

    const cpuPct = Number(m.cpuLoadPct) || 0;
    updateHwBar(els.cpuVal, els.cpuBarFill, cpuPct);
    els.hwCpu.title = `CPU: ${cpuPct}%`;

    const gpuPct = typeof m.gpuLoadPct === "number" ? m.gpuLoadPct : null;
    updateHwBar(els.gpuVal, els.gpuBarFill, gpuPct);
    els.hwGpu.title =
      gpuPct !== null
        ? `GPU (${m.gpuName || "Gráfica"}): ${gpuPct}%`
        : "GPU: midiendo o sin sensor activo";

    if (Array.isArray(m.disks) && m.disks.length > 0) {
      state.availableDisks = m.disks;
    } else if (m.diskDrive) {
      state.availableDisks = [
        {
          drive: m.diskDrive,
          usedPct: Number(m.diskLoadPct) || 0,
          freeGb: m.diskFreeGb || 0,
          totalGb: m.diskTotalGb || 0,
        },
      ];
    }
    const showDisk = state.modalOpen
      ? document.getElementById("set-disk-docklet").checked
      : state.config?.settings?.showDiskDocklet !== false;
    const selDisks = state.modalOpen
      ? state.draftSelectedDisks
      : state.config?.settings?.selectedDisks;
    renderSelectedDisksInDock(selDisks, showDisk);
  }
}

// ==================== INICIALIZACIÓN Y EVENTOS ====================
async function init() {
  setupPreferences(loadDiagnosticLogs);
  state.config = await invokeCmd("get_app_config");
  await loadLocalIconPack();
  applySettingsToDom(state.config.settings);
  await renderDockItems();
  renderAiDocklet();
  updateClock();
  await pollSystemAndWindows();
  await loadPowerPlans();

  // Si GrowthDock se actualizó con nuevas reglas de iconos (ej. Dota 2 / Antigravity / siluetas mono),
  // refrescar automáticamente en segundo plano una vez sin bloquear el arranque.
  const activeIconTheme = normalizeIconTheme(state.config?.settings?.iconTheme || "original");
  if (
    state.localIconPack?.needsUpgrade &&
    (state.localIconPack.syncedCount > 0 || activeIconTheme !== "original")
  ) {
    syncLocalIconPack(false, true);
  }

  // Monitor de hardware (RAM/CPU/GPU/Disco): solo lectura al clic izquierdo (clic derecho -> Administrador de tareas)
  els.hwDocklet.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    showContextMenuAt(ev.clientX, ev.clientY, [
      {
        label: "Abrir Administrador de tareas",
        onClick: () =>
          invokeCmd("launch_dock_item", {
            target: "C:\\Windows\\System32\\Taskmgr.exe",
            args: null,
          }),
      },
      { label: "Configurar sensores visibles…", onClick: openSettingsModal },
    ]);
  });

  // Píldora minimalista de Plan de Energía (solo icono de batería en barra):
  // - Clic izquierdo -> abre Energía y descanso para ver porcentaje y elegir plan
  // - Clic derecho -> menú rápido con cada plan y su porcentaje
  els.powerPlanDocklet.addEventListener("click", () => openPowerModal());
  els.powerPlanDocklet.addEventListener("contextmenu", async (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    if (!state.powerPlans.length) {
      await loadPowerPlans();
    }
    const menuItems = state.powerPlans.map((plan) => {
      const info = classifyPowerPlan(plan.name);
      return {
        label: `${plan.active ? "● " : ""}${plan.name} (${info.pct}%)`,
        onClick: async () => {
          if (plan.active) return;
          try {
            const updated = await invokeCmd("set_power_plan", { guid: plan.guid });
            if (Array.isArray(updated)) {
              state.powerPlans = updated;
              renderPowerPlans();
            }
            showToast(`Plan de energía: ${plan.name} (${info.pct}%)`);
          } catch (err) {
            showToast(String(err));
          }
        },
      };
    });
    if (menuItems.length > 0) menuItems.push("sep");
    menuItems.push({ label: "Abrir Energía y descanso…", onClick: openPowerModal });
    showContextMenuAt(ev.clientX, ev.clientY, menuItems);
  });

  // Docklet de Puertos / Servidores Dev -> abrir administrador de puertos
  els.devPortsDocklet.addEventListener("click", openDevPortsModal);
  els.devPortsDocklet.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    showContextMenuAt(ev.clientX, ev.clientY, [
      { label: "Administrar puertos y apps dev…", onClick: openDevPortsModal },
      { label: "↻ Escanear puertos ahora", onClick: () => refreshDevPorts(false) },
      { label: "Ajustes de GrowthDock…", onClick: openSettingsModal },
    ]);
  });

  document.getElementById("close-dev-ports-modal").addEventListener("click", closeDevPortsModal);
  document.getElementById("btn-refresh-dev-ports").addEventListener("click", () =>
    refreshDevPorts(state.devPortsIncludeAll)
  );
  els.tabPortsDev.addEventListener("click", async () => {
    state.devPortsIncludeAll = false;
    await refreshDevPorts(false);
    renderDevPortsModal();
  });
  els.tabPortsAll.addEventListener("click", async () => {
    state.devPortsIncludeAll = true;
    await refreshDevPorts(true);
    renderDevPortsModal();
  });
  els.devPortsSearch.addEventListener("input", (ev) => {
    state.devPortsQuery = ev.target.value;
    renderDevPortsModal();
  });

  // Controles de la micro-fila inferior adherida (bandeja e iconos del sistema)
  document.querySelectorAll("[data-tray-action]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const action = btn.dataset.trayAction;
      try {
        await invokeCmd("run_system_tray_action", { action });
      } catch (err) {
        showToast(String(err));
      }
    });
    btn.addEventListener("contextmenu", async (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      const action = btn.dataset.trayAction;
      const ctxMap = {
        "network-settings": "network-context",
        "sound-settings": "volume-context",
        notifications: "notifications-context",
      };
      const ctxAction = ctxMap[action];
      if (!ctxAction) return;
      try {
        await invokeCmd("run_system_tray_action", { action: ctxAction });
      } catch (err) {
        showToast(String(err));
      }
    });
  });

  // Docklet de Clima -> abrir modal detallado / configurar código postal o ciudad
  els.weatherDocklet.addEventListener("click", openWeatherModal);
  els.weatherDocklet.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    showContextMenuAt(ev.clientX, ev.clientY, [
      { label: "Ver detalles / cambiar ubicación…", onClick: openWeatherModal },
      { label: "↻ Actualizar clima ahora", onClick: () => loadWeather(true) },
      { label: "Ajustes de GrowthDock…", onClick: openSettingsModal },
    ]);
  });

  document.getElementById("close-weather-modal").addEventListener("click", closeWeatherModal);
  document.getElementById("btn-refresh-weather-modal").addEventListener("click", async () => {
    const btn = document.getElementById("btn-refresh-weather-modal");
    btn.disabled = true;
    btn.textContent = "Actualizando…";
    try {
      await loadWeather(true);
    } finally {
      btn.disabled = false;
      btn.textContent = "↻ Actualizar";
    }
  });
  els.weatherQuickForm.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const loc = document.getElementById("quick-weather-location").value.trim();
    const unit = document.getElementById("quick-weather-unit").value === "F" ? "F" : "C";
    const key = document.getElementById("quick-meteum-key").value.trim();
    if (!loc) return;
    const btn = document.getElementById("btn-save-quick-weather");
    btn.disabled = true;
    btn.textContent = "Buscando…";
    try {
      const snap = await invokeCmd("get_weather", {
        location: loc,
        unit,
        meteumApiKey: key,
        force: true,
      });
      const nextSettings = {
        ...state.config.settings,
        showWeatherDocklet: true,
        weatherLocation: loc,
        weatherUnit: unit,
        meteumApiKey: key,
      };
      state.config = await invokeCmd("save_settings", { settings: nextSettings });
      state.weather = snap;
      state.weatherLastFetchedAt = Date.now();
      applySettingsToDom(state.config.settings);
      renderWeatherDocklet();
      renderWeatherModal();
      showToast(`Clima configurado: ${snap.locationName} (${formatTemp(snap.tempC, unit)})`);
    } catch (err) {
      showToast(String(err));
    } finally {
      btn.disabled = false;
      btn.textContent = "Aplicar";
    }
  });

  // Botón "Probar" ubicación de clima dentro de Ajustes
  document.getElementById("btn-test-weather").addEventListener("click", async () => {
    const loc = document.getElementById("set-weather-location").value.trim();
    const unit = document.getElementById("set-weather-unit").value === "F" ? "F" : "C";
    const key = document.getElementById("set-meteum-api-key").value.trim();
    if (!loc) {
      els.weatherTestResult.hidden = false;
      els.weatherTestResult.classList.add("error");
      els.weatherTestResult.textContent = "Ingresa un código postal o nombre de ciudad primero.";
      return;
    }
    const btn = document.getElementById("btn-test-weather");
    btn.disabled = true;
    btn.textContent = "…";
    els.weatherTestResult.hidden = false;
    els.weatherTestResult.classList.remove("error");
    els.weatherTestResult.textContent = `Buscando "${loc}"…`;
    try {
      const snap = await invokeCmd("get_weather", {
        location: loc,
        unit,
        meteumApiKey: key,
        force: true,
      });
      state.weather = snap;
      state.weatherLastFetchedAt = Date.now();
      renderWeatherDocklet();
      els.weatherTestResult.classList.remove("error");
      els.weatherTestResult.textContent = `✓ ${snap.locationName} · ${formatTemp(snap.tempC, unit)} · ${snap.conditionLabel} (${snap.provider})`;
    } catch (err) {
      els.weatherTestResult.classList.add("error");
      els.weatherTestResult.textContent = `✗ ${String(err)}`;
    } finally {
      btn.disabled = false;
      btn.textContent = "Probar";
    }
  });

  // Selector de tema y paleta de resplandor CyberNeon en vivo
  document.getElementById("set-theme").addEventListener("change", (ev) => {
    const chosen = ev.target.value;
    document.body.dataset.theme = chosen;
    applyDockletTheme(els.setDockletTheme.value);
    const isCyber = chosen === "cyber-neon";
    els.cyberNeonPaletteRow.hidden = !isCyber;
    if (isCyber) {
      applyCyberNeonColor(state.draftCyberNeonColor);
      renderCyberNeonSwatches(state.draftCyberNeonColor);
    }
  });

  els.setDockletTheme.addEventListener("change", () => {
    applyDockletTheme(els.setDockletTheme.value);
    syncHitRect();
  });

  // Selector de Tema de Iconos con vista previa inmediata + sincronización local bajo demanda
  if (els.setIconTheme) {
    els.setIconTheme.addEventListener("change", async (ev) => {
      const chosen = normalizeIconTheme(ev.target.value);
      if (state.config?.settings) {
        state.config.settings.iconTheme = chosen;
      }
      document.body.dataset.iconTheme = chosen;
      applyDockletTheme(els.setDockletTheme.value);
      await renderDockItems();
      const needsPack =
        chosen === "dashboard-color" ||
        chosen === "minimal-white" ||
        chosen === "minimal-dark" ||
        chosen === "neon-glow";
      if (needsPack && (!state.localIconPack || state.localIconPack.syncedCount === 0)) {
        syncLocalIconPack(false, false);
      }
    });
  }
  if (els.btnSyncIconPack) {
    els.btnSyncIconPack.addEventListener("click", (ev) => {
      syncLocalIconPack(Boolean(ev.shiftKey), false);
    });
  }
  if (els.btnOpenIconPackDir) {
    els.btnOpenIconPackDir.addEventListener("click", async () => {
      try {
        await invokeCmd("open_icon_packs_folder");
      } catch (err) {
        showToast(String(err));
      }
    });
  }
  els.setCyberNeonPicker.addEventListener("input", (ev) => {
    const hex = applyCyberNeonColor(ev.target.value);
    renderCyberNeonSwatches(hex);
    els.setCyberNeonHex.value = hex.toUpperCase();
  });
  els.setCyberNeonHex.addEventListener("input", (ev) => {
    const raw = ev.target.value.trim();
    if (/^#?[0-9a-fA-F]{6}$/.test(raw) || /^#?[0-9a-fA-F]{3}$/.test(raw)) {
      const hex = applyCyberNeonColor(raw);
      renderCyberNeonSwatches(hex);
    }
  });
  els.setCyberNeonHex.addEventListener("blur", () => {
    const hex = applyCyberNeonColor(els.setCyberNeonHex.value);
    renderCyberNeonSwatches(hex);
    els.setCyberNeonHex.value = hex.toUpperCase();
  });

  document.getElementById("btn-refresh-plans").addEventListener("click", loadPowerPlans);
  document.getElementById("btn-refresh-disks").addEventListener("click", loadAvailableDisks);
  document.getElementById("btn-refresh-logs").addEventListener("click", loadDiagnosticLogs);
  document.getElementById("btn-copy-logs").addEventListener("click", async () => {
    const text = `=== Estado ===\n${els.diagTaskbarStatus.textContent}\n\n=== Logs ===\n${els.diagLogsView.textContent}`;
    try {
      await navigator.clipboard.writeText(text);
      showToast("Logs copiados al portapapeles");
    } catch {
      showToast("No se pudo copiar; selecciona el texto manualmente");
    }
  });
  document.getElementById("btn-open-logs-dir").addEventListener("click", async () => {
    try {
      await invokeCmd("open_logs_folder");
    } catch (err) {
      showToast(String(err));
    }
  });
  document.getElementById("btn-clear-logs").addEventListener("click", async () => {
    try {
      const snap = await invokeCmd("clear_diagnostic_logs");
      if (snap) {
        els.diagTaskbarStatus.textContent = snap.taskbarSummary || "";
        els.diagLogsView.textContent = (snap.entries || []).join("\n");
      }
      showToast("Logs limpiados");
    } catch (err) {
      showToast(String(err));
    }
  });

  // Hover persistente sobre el popover de sesiones activas
  els.sessionsPopover.addEventListener("pointerenter", cancelPopoverHide);
  els.sessionsPopover.addEventListener("pointerleave", () => schedulePopoverHide(180));

  // Puntero para magnificación parabólica
  els.dockShell.addEventListener("pointermove", (ev) => {
    state.pointer.active = true;
    state.pointer.x = ev.clientX;
    state.pointer.y = ev.clientY;
  });
  els.dockShell.addEventListener("pointerleave", () => {
    state.pointer.active = false;
  });

  // Buscador del pack de iconos SVG
  els.iconSearch.addEventListener("input", (ev) => {
    state.iconPicker.query = ev.target.value;
    renderIconPicker();
  });

  // Pestañas y buscador de aplicaciones instaladas
  els.tabInstalled.addEventListener("click", () => {
    switchItemModalTab("installed");
    loadInstalledApps(false);
  });
  els.tabManual.addEventListener("click", () => switchItemModalTab("manual"));
  els.installedSearch.addEventListener("input", (ev) => {
    state.installedApps.query = ev.target.value;
    renderInstalledApps();
  });
  els.btnRefreshInstalled.addEventListener("click", () => loadInstalledApps(true));

  const extractNameFromPath = (p, isFolder) => {
    const clean = p.replace(/[\\/]+$/, "");
    if (/^[a-zA-Z]:$/.test(clean)) return `Disco ${clean[0].toUpperCase()}`;
    const parts = clean.split(/[\\/]/);
    const last = parts[parts.length - 1] || clean;
    return isFolder ? last : last.replace(/\.(exe|lnk|bat|cmd|msc)$/i, "");
  };

  const browsePathIntoForm = async (mode) => {
    try {
      const picked = await invokeCmd("pick_path_dialog", { mode });
      if (!picked) return;
      const isFolder = mode === "folder";
      document.getElementById("item-target").value = picked;
      document.getElementById("item-kind").value = isFolder ? "folder" : "app";
      const nameInput = document.getElementById("item-name");
      if (!nameInput.value.trim()) {
        nameInput.value = extractNameFromPath(picked, isFolder);
      }
      if (isFolder && !state.iconPicker.selected) {
        state.iconPicker.selected = "svg:folder";
        updateSelectedIconPreview();
        renderIconPicker();
      }
    } catch (err) {
      showToast(String(err));
    }
  };

  const quickBrowseAndPinFolder = async () => {
    try {
      const picked = await invokeCmd("pick_path_dialog", { mode: "folder" });
      if (!picked) return;
      const name = extractNameFromPath(picked, true);
      const items = [
        ...state.config.items,
        {
          id: `folder-${Date.now()}`,
          name,
          target: picked,
          args: null,
          icon: null,
          kind: "folder",
        },
      ];
      state.config = await invokeCmd("save_dock_items", { items });
      await renderDockItems();
      closeItemModal();
      showToast(`Carpeta "${name}" añadida al Dock`);
    } catch (err) {
      showToast(String(err));
    }
  };

  document
    .getElementById("btn-browse-folder")
    .addEventListener("click", () => browsePathIntoForm("folder"));
  document
    .getElementById("btn-browse-file")
    .addEventListener("click", () => browsePathIntoForm("file"));
  document
    .getElementById("btn-quick-folder")
    .addEventListener("click", quickBrowseAndPinFolder);

  // Clic derecho en el fondo del dock
  els.dockShell.addEventListener("contextmenu", (ev) => {
    if (ev.target.closest(".dock-item")) return;
    ev.preventDefault();
    const isStacked = getGroupingMode() === "stacked";
    showContextMenuAt(ev.clientX, ev.clientY, [
      { label: "Abrir Monitor de Uso IA", onClick: () => invokeCmd("toggle_ai_monitor") },
      { label: "Energía y descanso automático…", onClick: openPowerModal },
      { label: "Agregar acceso directo…", onClick: () => openItemModal(null) },
      { label: "Examinar y agregar carpeta…", onClick: quickBrowseAndPinFolder },
      {
        label: "Agregar separador",
        onClick: async () => {
          const items = [
            ...state.config.items,
            { id: `sep-${Date.now()}`, name: "Separador", target: "", kind: "separator" },
          ];
          state.config = await invokeCmd("save_dock_items", { items });
          await renderDockItems();
        },
      },
      "sep",
      {
        label: isStacked
          ? "Multi-ventana: Cambiar a 1 icono por ventana"
          : "Multi-ventana: Cambiar a apilar sesiones",
        onClick: async () => {
          const nextMode = isStacked ? "separate" : "stacked";
          const nextSettings = { ...state.config.settings, windowGrouping: nextMode };
          state.config = await invokeCmd("save_settings", { settings: nextSettings });
          closeSessionsPopover();
          await renderDockItems();
          showToast(
            nextMode === "stacked"
              ? "Modo apilado: pasa el cursor para ver sesiones activas"
              : "Modo separado: un icono por cada ventana abierta"
          );
        },
      },
      {
        label: state.config.settings.hideWindowsTaskbar
          ? "Mostrar barra de tareas de Windows"
          : "Ocultar barra de tareas de Windows",
        onClick: async () => {
          const next = !state.config.settings.hideWindowsTaskbar;
          await invokeCmd("set_taskbar_hidden", { hide: next });
          state.config.settings.hideWindowsTaskbar = next;
          applySettingsToDom(state.config.settings);
        },
      },
      { label: "↻ Actualizar iconos de tus apps", onClick: () => syncLocalIconPack(false, false) },
      { label: "Ajustes de GrowthDock…", onClick: openSettingsModal },
      "sep",
      {
        label: "Salir (restaura barra Windows)",
        danger: true,
        onClick: () => invokeCmd("quit_app"),
      },
    ]);
  });

  document.addEventListener("click", () => {
    if (state.contextMenuOpen) closeContextMenu();
  });

  // Botón Docklet IA -> abrir / alternar ventana dedicada (clic derecho cambia estilo 1 / 2)
  els.aiDocklet.addEventListener("click", () => invokeCmd("toggle_ai_monitor"));
  els.aiDocklet.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    const cur = state.config.settings?.aiDockletStyle || "compact-stack";
    const isCompact = cur === "compact-stack";
    showContextMenuAt(ev.clientX, ev.clientY, [
      { label: "Abrir Monitor IA completo", onClick: () => invokeCmd("toggle_ai_monitor") },
      {
        label: isCompact
          ? "Cambiar a Estilo 1 (Tarjetas en 3 columnas)"
          : "Cambiar a Estilo 2 (Compacto 1 col × 3 filas)",
        onClick: async () => {
          const nextStyle = isCompact ? "cards" : "compact-stack";
          const nextSettings = { ...state.config.settings, aiDockletStyle: nextStyle };
          state.config = await invokeCmd("save_settings", { settings: nextSettings });
          renderAiDocklet();
          showToast(
            nextStyle === "compact-stack"
              ? "Docklet IA: Estilo 2 compacto (1 col × 3 filas)"
              : "Docklet IA: Estilo 1 tarjetas (3 columnas)"
          );
        },
      },
    ]);
  });
  els.aiDocklet.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter" || ev.key === " ") {
      ev.preventDefault();
      invokeCmd("toggle_ai_monitor");
    }
  });

  // Cajón deslizable sutil con flecha (hover + clic)
  let drawerCloseTimer = null;
  let drawerSettleTimer = null;

  const openControlsDrawer = () => {
    clearTimeout(drawerCloseTimer);
    if (!els.controlsDrawer.classList.contains("open")) {
      els.controlsDrawer.classList.add("open");
      els.controlsDrawerHandle.setAttribute("aria-expanded", "true");
      clearTimeout(drawerSettleTimer);
      drawerSettleTimer = setTimeout(() => {
        if (els.controlsDrawer.classList.contains("open")) {
          els.controlsDrawer.classList.add("settled");
          syncHitRect();
        }
      }, 240);
      syncHitRect();
    }
  };

  const closeControlsDrawer = (delay = 320) => {
    clearTimeout(drawerCloseTimer);
    drawerCloseTimer = setTimeout(() => {
      clearTimeout(drawerSettleTimer);
      els.controlsDrawer.classList.remove("settled");
      els.controlsDrawer.classList.remove("open");
      els.controlsDrawerHandle.setAttribute("aria-expanded", "false");
      syncHitRect();
    }, delay);
  };

  els.controlsDrawer.addEventListener("pointerenter", openControlsDrawer);
  els.controlsDrawer.addEventListener("pointerleave", () => closeControlsDrawer(320));
  els.controlsDrawerHandle.addEventListener("click", (ev) => {
    ev.stopPropagation();
    if (els.controlsDrawer.classList.contains("open")) {
      closeControlsDrawer(0);
    } else {
      openControlsDrawer();
    }
  });

  // Botones de acción rápida
  els.btnAddItem.addEventListener("click", () => openItemModal(null));
  els.btnPower.addEventListener("click", openPowerModal);
  els.btnSettings.addEventListener("click", openSettingsModal);

  // Modal de Energía y Descanso Automático
  document.getElementById("close-power-modal").addEventListener("click", closePowerModal);
  document.getElementById("cancel-power-modal").addEventListener("click", closePowerModal);

  document.querySelectorAll("[data-power-now]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const action = btn.dataset.powerNow;
      closePowerModal();
      try {
        await invokeCmd("run_power_action", { action });
        if (action === "display-off") showToast("Apagando pantalla…");
        else if (action === "suspend") showToast("Suspendiendo equipo…");
        else if (action === "lock") showToast("Bloqueando sesión…");
      } catch (err) {
        showToast(String(err));
      }
    });
  });

  document.querySelectorAll("[data-preset-min]").forEach((chip) => {
    chip.addEventListener("click", () => {
      document.querySelectorAll("[data-preset-min]").forEach((c) => c.classList.remove("active"));
      chip.classList.add("active");
      document.getElementById("pwr-minutes").value = chip.dataset.presetMin;
    });
  });

  document.getElementById("btn-cancel-power-timer").addEventListener("click", async () => {
    const status = await invokeCmd("cancel_power_timer");
    renderPowerTimerStatus(status);
    showToast("Temporizador de descanso cancelado");
  });

  els.powerTimerForm.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const action = document.getElementById("pwr-action").value;
    const durationMinutes = Number(document.getElementById("pwr-minutes").value) || 30;
    const repeat = document.getElementById("pwr-repeat").checked;
    try {
      const status = await invokeCmd("schedule_power_timer", {
        action,
        durationMinutes,
        repeat,
        label: null,
      });
      renderPowerTimerStatus(status);
      closePowerModal();
      showToast(`Programado: ${status.label}`);
    } catch (err) {
      showToast(String(err));
    }
  });
  els.btnToggleTaskbar.addEventListener("click", async () => {
    const next = !state.config.settings.hideWindowsTaskbar;
    await invokeCmd("set_taskbar_hidden", { hide: next });
    state.config.settings.hideWindowsTaskbar = next;
    applySettingsToDom(state.config.settings);
    showToast(
      next
        ? "Barra de tareas de Windows oculta (GrowthDock activo)"
        : "Barra de tareas de Windows restaurada"
    );
  });

  // Controles de modales
  document.getElementById("close-settings").addEventListener("click", () => closeSettingsModal(false));
  document.getElementById("cancel-settings").addEventListener("click", () => closeSettingsModal(false));
  document.getElementById("btn-quit-app").addEventListener("click", () => invokeCmd("quit_app"));

  document.getElementById("set-icon-size").addEventListener("input", (ev) => {
    const px = Number(ev.target.value) || 50;
    document.getElementById("lbl-icon-size").textContent = String(px);
    // Aplicar vista previa en vivo respetando la adaptabilidad al ancho de pantalla
    if (state.config?.settings) {
      state.config.settings.iconSize = px;
    }
    computeAdaptiveSizes();
    const eff = state.adaptiveIconSize || px;
    document.querySelectorAll(".dock-item").forEach((el) => {
      el.style.width = `${eff}px`;
      el.style.height = `${eff}px`;
    });
    syncHitRect();
  });
  document.getElementById("set-mag").addEventListener("input", (ev) => {
    document.getElementById("lbl-mag").textContent = Number(ev.target.value).toFixed(2);
  });
  document.getElementById("set-opacity").addEventListener("input", (ev) => {
    document.getElementById("lbl-opacity").textContent = ev.target.value;
  });
  document.getElementById("set-edge-offset").addEventListener("input", (ev) => {
    document.getElementById("lbl-edge-offset").textContent = ev.target.value;
    document.documentElement.style.setProperty("--edge-offset", `${ev.target.value}px`);
  });
  document.getElementById("set-autohide-delay").addEventListener("input", (ev) => {
    document.getElementById("lbl-autohide-delay").textContent = Number(ev.target.value).toFixed(1);
  });

  // Cerrar modales al hacer clic fuera de la tarjeta o presionar Escape
  els.settingsModal.addEventListener("click", (ev) => {
    if (ev.target === els.settingsModal) closeSettingsModal(false);
  });
  els.itemModal.addEventListener("click", (ev) => {
    if (ev.target === els.itemModal) closeItemModal();
  });
  els.powerModal.addEventListener("click", (ev) => {
    if (ev.target === els.powerModal) closePowerModal();
  });
  els.weatherModal.addEventListener("click", (ev) => {
    if (ev.target === els.weatherModal) closeWeatherModal();
  });
  els.devPortsModal.addEventListener("click", (ev) => {
    if (ev.target === els.devPortsModal) closeDevPortsModal();
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape") return;
    if (state.contextMenuOpen) closeContextMenu();
    else if (state.popover.open) closeSessionsPopover();
    else if (els.settingsModal.classList.contains("open")) closeSettingsModal(false);
    else if (els.itemModal.classList.contains("open")) closeItemModal();
    else if (els.powerModal.classList.contains("open")) closePowerModal();
    else if (els.weatherModal.classList.contains("open")) closeWeatherModal();
    else if (els.devPortsModal.classList.contains("open")) closeDevPortsModal();
  });
  window.addEventListener("blur", () => {
    state.pointer.active = false;
    if (state.contextMenuOpen) closeContextMenu();
  });

  // Vista previa en vivo al encender/apagar los interruptores de herramientas
  const liveWidgetSwitchIds = [
    "set-clock-docklet",
    "set-ram-docklet",
    "set-cpu-docklet",
    "set-gpu-docklet",
    "set-disk-docklet",
    "set-power-plan-docklet",
    "set-weather-docklet",
    "set-dev-ports-docklet",
    "set-system-tray-bar",
    "set-ai-docklet",
  ];
  liveWidgetSwitchIds.forEach((id) => {
    document.getElementById(id).addEventListener("change", () => {
      const diskChecked = document.getElementById("set-disk-docklet").checked;
      const weatherChecked = document.getElementById("set-weather-docklet").checked;
      const devPortsChecked = document.getElementById("set-dev-ports-docklet").checked;
      const trayBarChecked = document.getElementById("set-system-tray-bar").checked;
      els.diskSelectorRow.hidden = !diskChecked;
      els.weatherConfigRow.hidden = !weatherChecked;
      if (diskChecked && state.availableDisks.length === 0) {
        loadAvailableDisks();
      } else if (diskChecked) {
        renderDiskSelectorChips();
      }
      if (devPortsChecked) refreshDevPorts(false);
      if (trayBarChecked) refreshSystemTray();
      applySettingsToDom({
        ...state.config.settings,
        theme: document.getElementById("set-theme").value,
        dockletTheme: els.setDockletTheme.value,
        cyberNeonColor: state.draftCyberNeonColor,
        showClockDocklet: document.getElementById("set-clock-docklet").checked,
        showRamDocklet: document.getElementById("set-ram-docklet").checked,
        showCpuDocklet: document.getElementById("set-cpu-docklet").checked,
        showGpuDocklet: document.getElementById("set-gpu-docklet").checked,
        showDiskDocklet: diskChecked,
        selectedDisks: state.draftSelectedDisks,
        showPowerPlanDocklet: document.getElementById("set-power-plan-docklet").checked,
        showWeatherDocklet: weatherChecked,
        showDevPortsDocklet: devPortsChecked,
        showSystemTrayBar: trayBarChecked,
        showAiDocklet: document.getElementById("set-ai-docklet").checked,
      });
    });
  });

  els.settingsForm.addEventListener("submit", async (ev) => {
    cancelMouseCapture();
    ev.preventDefault();
    const prevLoc = state.config.settings.weatherLocation || "";
    const prevUnit = state.config.settings.weatherUnit || "C";
    const prevKey = state.config.settings.meteumApiKey || "";
    const nextLoc = document.getElementById("set-weather-location").value.trim();
    const nextUnit = document.getElementById("set-weather-unit").value === "F" ? "F" : "C";
    const nextKey = document.getElementById("set-meteum-api-key").value.trim();

    const nextSettings = {
      ...state.config.settings,
      position: document.getElementById("set-position").value,
      theme: document.getElementById("set-theme").value,
      iconTheme: normalizeIconTheme(els.setIconTheme?.value || state.config.settings.iconTheme),
      dockletTheme: els.setDockletTheme.value,
      ...shortcutSettings(),
      cyberNeonColor: normalizeHexColor(
        document.getElementById("set-cyber-neon-hex").value || state.draftCyberNeonColor
      ),
      iconSize: Number(document.getElementById("set-icon-size").value),
      magnification: Number(document.getElementById("set-mag").value),
      opacity: Number(document.getElementById("set-opacity").value) / 100,
      edgeOffsetPx: Number(document.getElementById("set-edge-offset").value),
      windowGrouping: document.getElementById("set-window-grouping").value,
      showRunningBadge: document.getElementById("set-running-badge").checked,
      alwaysOnTop: document.getElementById("set-always-on-top").checked,
      hideWindowsTaskbar: document.getElementById("set-hide-taskbar").checked,
      autoHide: document.getElementById("set-autohide").checked,
      autoHideDelayMs: Math.round(
        (Number(document.getElementById("set-autohide-delay").value) || 1.2) * 1000
      ),
      showReflections: document.getElementById("set-reflections").checked,
      showRunningApps: document.getElementById("set-running").checked,
      mergePinnedRunning: document.getElementById("set-merge-pinned-running")?.checked !== false,
      showAiDocklet: document.getElementById("set-ai-docklet").checked,
      aiDockletStyle: document.getElementById("set-ai-style").value,
      showClockDocklet: document.getElementById("set-clock-docklet").checked,
      showRamDocklet: document.getElementById("set-ram-docklet").checked,
      showCpuDocklet: document.getElementById("set-cpu-docklet").checked,
      showGpuDocklet: document.getElementById("set-gpu-docklet").checked,
      showDiskDocklet: document.getElementById("set-disk-docklet").checked,
      selectedDisks: [...state.draftSelectedDisks],
      showPowerPlanDocklet: document.getElementById("set-power-plan-docklet").checked,
      showWeatherDocklet: document.getElementById("set-weather-docklet").checked,
      showDevPortsDocklet: document.getElementById("set-dev-ports-docklet").checked,
      showSystemTrayBar: document.getElementById("set-system-tray-bar").checked,
      weatherLocation: nextLoc,
      weatherUnit: nextUnit,
      meteumApiKey: nextKey,
    };

    if (/^(Shift\+)?([A-Z0-9]|Space)$/.test(nextSettings.dockShortcut)) {
      showSettingsError("Añade Ctrl, Alt o Win al atajo para no interferir con la escritura.");
      return;
    }
    try {
      state.config = await invokeCmd("save_settings", { settings: nextSettings });
    } catch (error) {
      showSettingsError(error);
      return;
    }
    applySettingsToDom(state.config.settings);
    await renderDockItems();
    renderAiDocklet();
    if (nextLoc !== prevLoc || nextUnit !== prevUnit || nextKey !== prevKey) {
      state.weather = null;
      loadWeather(true);
    } else {
      renderWeatherDocklet();
    }
    await closeSettingsModal(true);
    showToast("Ajustes guardados");
  });

  document.getElementById("close-item-modal").addEventListener("click", closeItemModal);
  document.getElementById("cancel-item-modal").addEventListener("click", closeItemModal);

  els.itemForm.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const existingId = document.getElementById("item-id").value;
    const kind = document.getElementById("item-kind").value;
    const newItem = {
      id: existingId || `item-${Date.now()}`,
      name: document.getElementById("item-name").value.trim() || "Acceso",
      kind,
      target: kind === "separator" ? "" : document.getElementById("item-target").value.trim(),
      args: document.getElementById("item-args").value.trim() || null,
      icon: document.getElementById("item-icon").value || null,
    };

    const items = [...state.config.items];
    const idx = items.findIndex((x) => x.id === newItem.id);
    if (idx >= 0) items[idx] = newItem;
    else items.push(newItem);

    state.config = await invokeCmd("save_dock_items", { items });
    if (newItem.target) {
      const k = newItem.target.toLowerCase();
      state.iconDataCache.delete(k);
      state.iconFailedAt.delete(k);
      invokeCmd("invalidate_icon_cache", { path: newItem.target }).catch(() => {});
    }
    if (newItem.icon && newItem.icon.startsWith("dash:")) {
      const slug = newItem.icon.slice(5).trim();
      if (slug) {
        invokeCmd("cache_single_dashboard_icon", { slug })
          .then((bundle) => {
            if (bundle) {
              state.localIconPack = bundle;
              setLocalIconPackBundle(bundle);
              renderDockItems();
            }
          })
          .catch((err) => {
            showToast(String(err));
          });
      }
    }
    await renderDockItems();
    closeItemModal();
    showToast("Acceso guardado en GrowthDock");
  });

  // Eventos desde el backend Rust (Tauri)
  await listenEvent("dock-pointer-left", () => {
    state.pointer.active = false;
  });

  await listenEvent("dock-reveal-changed", (revealed) => {
    document.body.dataset.revealed = String(Boolean(revealed));
    if (!revealed) {
      state.pointer.active = false;
      closeSessionsPopover();
      if (state.contextMenuOpen) closeContextMenu();
      closeControlsDrawer(0);
    } else {
      // Sincronizar reloj, IA, clima y rect visible al volver a revelarse el dock
      updateClock();
      renderAiDocklet(true);
      renderWeatherDocklet();
      if (
        state.config?.settings?.showWeatherDocklet !== false &&
        state.config?.settings?.weatherLocation &&
        Date.now() - state.weatherLastFetchedAt > 15 * 60 * 1000
      ) {
        loadWeather(false);
      }
      pollSystemAndWindows(true);
      setTimeout(() => {
        computeAdaptiveSizes();
        syncHitRect();
      }, 280);
    }
  });

  await listenEvent("config-updated", async (cfg) => {
    if (!cfg) return;
    state.config = cfg;
    applySettingsToDom(cfg.settings);
    await renderDockItems();
    renderAiDocklet();
  });

  await listenEvent("subscriptions-updated", (subs) => {
    if (!state.config || !Array.isArray(subs)) return;
    state.config.subscriptions = subs;
    if (document.body.dataset.revealed !== "false" || state.modalOpen) {
      renderAiDocklet(false);
    }
  });

  await listenEvent("dock-files-dropped", async (paths) => {
    if (!Array.isArray(paths) || paths.length === 0) return;
    state.config = await invokeCmd("add_dropped_paths", { paths });
    await renderDockItems();
    showToast(`Agregado${paths.length > 1 ? "s" : ""} ${paths.length} elemento(s) al Dock`);
  });

  await listenEvent("power-timer-updated", (status) => {
    renderPowerTimerStatus(status);
  });

  await listenEvent("power-break-triggered", (message) => {
    showToast(typeof message === "string" ? message : "¡Tiempo de descanso!");
  });

  const initialPower = await invokeCmd("get_power_timer_status");
  if (initialPower) renderPowerTimerStatus(initialPower);
  renderWeatherDocklet();
  loadWeather(false);
  refreshDevPorts(false);
  refreshSystemTray();

  const ro = new ResizeObserver(() => syncHitRect());
  ro.observe(els.dockShell);
  window.addEventListener("resize", () => {
    computeAdaptiveSizes();
    syncHitRect();
  });

  // Actualizar reloj y docklet IA SOLO cuando el dock está visible (cero repintados cuando está oculto)
  setInterval(() => {
    if (document.body.dataset.revealed === "false" && !state.modalOpen) {
      return;
    }
    updateClock();
    renderAiDocklet();
    if (state.powerTimer?.active) {
      renderPowerTimerStatus(state.powerTimer);
    }
  }, 1000);
  setInterval(() => {
    if (document.body.dataset.revealed === "false" && !state.modalOpen) {
      return;
    }
    pollSystemAndWindows();
  }, 2200);
  // Actualizar clima cada 15 minutos SOLO si el dock está visible
  setInterval(() => {
    if (document.body.dataset.revealed === "false" && !state.modalOpen) {
      return;
    }
    if (state.config?.settings?.showWeatherDocklet !== false && state.config?.settings?.weatherLocation) {
      loadWeather(false);
    }
  }, 15 * 60 * 1000);

  requestAnimationFrame(animateMagnification);
}

init();
