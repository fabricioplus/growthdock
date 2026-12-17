import {
  accentColor,
  calcPct,
  escapeHtml,
  formatCountdown,
  invokeCmd,
  listenEvent,
} from "./bridge.js";
import { getProviderSvg } from "./icons-svg.js";

const state = {
  config: null,
  subscriptions: [],
  telemetryByProvider: new Map(),
  pinned: false,
  dirty: false,
  remaining: false,
};

const els = {
  aiGrid: document.getElementById("ai-grid"),
  meterModes: document.querySelectorAll("[data-meter]"),
  sumCount: document.getElementById("sum-count"),
  sumNextReset: document.getElementById("sum-next-reset"),
  btnSyncLocal: document.getElementById("btn-sync-local"),
  btnPin: document.getElementById("btn-pin"),
  btnHide: document.getElementById("btn-hide"),
};

const RING_RADIUS = 29;
const RING_CIRC = 2 * Math.PI * RING_RADIUS;

function formatLocalEta(isoString) {
  const ms = Date.parse(isoString);
  if (Number.isNaN(ms)) return "--";
  const d = new Date(ms);
  const now = new Date();
  const sameDay =
    d.getDate() === now.getDate() &&
    d.getMonth() === now.getMonth() &&
    d.getFullYear() === now.getFullYear();

  const time = d.toLocaleTimeString("es-ES", { hour: "2-digit", minute: "2-digit" });
  if (sameDay) return `Hoy a las ${time}`;
  const datePart = d.toLocaleDateString("es-ES", {
    weekday: "short",
    day: "2-digit",
    month: "short",
  });
  return `${datePart}, ${time}`;
}

function formatRelativeAgo(isoString) {
  if (!isoString) return "Sin actividad reciente";
  const diffMin = Math.max(0, Math.floor((Date.now() - Date.parse(isoString)) / 60000));
  if (!Number.isFinite(diffMin)) return "Sin actividad reciente";
  if (diffMin < 1) return "Actualizado hace instantes";
  if (diffMin < 60) return `Hace ${diffMin} min`;
  const hrs = Math.floor(diffMin / 60);
  if (hrs < 24) return `Hace ${hrs} h`;
  return `Hace ${Math.floor(hrs / 24)} d`;
}

function getStatusColor(pct, threshold, accent) {
  if (pct >= 95) return "#f87171";
  if (pct >= threshold) return "#fbbf24";
  return accentColor(accent);
}

function pickPrimaryDisplay(sub) {
  const p = sub.primaryWindow;
  const s = sub.secondaryWindow;
  if (!s) return { main: p, mainSlot: "primary", subWin: null, subSlot: null };
  const pPct = calcPct(p);
  const sPct = calcPct(s);
  // Si la ventana de 5h está en 0% pero la semanal ya tiene uso, mostrar la semanal en el anillo principal
  if (pPct === 0 && sPct > 0) {
    return { main: s, mainSlot: "secondary", subWin: p, subSlot: "primary" };
  }
  return { main: p, mainSlot: "primary", subWin: s, subSlot: "secondary" };
}

function renderTelemetryHeader() {
  const tracked = state.subscriptions.filter((sub) => sub.autoTrackLocal !== false &&
    state.telemetryByProvider.get(sub.provider)?.detected).length;
  els.sumCount.textContent = `${tracked} / ${state.subscriptions.length}`;
}

function updateSummaryStrip() {
  let soonest = null;
  for (const sub of state.subscriptions) {
    if (sub.autoTrackLocal === false) continue;
    for (const win of [sub.primaryWindow, sub.secondaryWindow]) {
      const ms = Date.parse(win?.nextResetAt);
      if (Number.isFinite(ms) && ms > Date.now() && (!soonest || ms < soonest.ms)) {
        soonest = { ms, name: sub.name, iso: win.nextResetAt };
      }
    }
  }
  els.sumNextReset.textContent = soonest
    ? `${soonest.name} · ${formatCountdown(soonest.iso)}`
    : "Sin reinicios próximos";
}

function renderCards() {
  renderTelemetryHeader();
  els.aiGrid.innerHTML = "";

  for (const sub of state.subscriptions) {
    const picked = pickPrimaryDisplay(sub);
    const mainWin = picked.main;
    const subWin = picked.subWin;
    const mainPct = calcPct(mainWin);
    const threshold = sub.alertThresholdPct || 80;
    const ringColor = getStatusColor(mainPct, threshold, sub.accentColor);
    const displayedPct = state.remaining ? 100 - mainPct : mainPct;
    const offset = RING_CIRC * (1 - displayedPct / 100);
    const telemetry = state.telemetryByProvider.get(sub.provider);

    const card = document.createElement("article");
    card.className = "ai-card";
    card.style.setProperty("--card-accent", accentColor(sub.accentColor));
    if (mainPct >= 95) card.classList.add("is-critical");
    else if (mainPct >= threshold) card.classList.add("is-warning");

    // Cabecera limpia (sin botones de configuración manual)
    const modelChip = telemetry?.modelLatest
      ? `<span class="ai-model-chip">${escapeHtml(telemetry.modelLatest)}</span>`
      : "";
    const isConnected = sub.autoTrackLocal !== false && Boolean(telemetry?.detected);
    const statusClass = isConnected ? "sync-badge mode-exact" : "sync-badge";
    const statusLabel = sub.autoTrackLocal === false
      ? "En pausa"
      : !isConnected
      ? "Sin sesión"
      : telemetry.syncMode === "exact-server" || telemetry.syncMode === "cli-hook"
      ? "Conectado"
      : sub.primaryWindow.used > 0 || (sub.secondaryWindow && sub.secondaryWindow.used > 0)
      ? "Conectado"
      : "Activo";

    const header = document.createElement("div");
    header.className = "ai-card-header";
    header.innerHTML = `
      <div class="ai-identity">
        <div class="ai-logo">${getProviderSvg(sub.provider)}</div>
        <h3 class="ai-name">${escapeHtml(sub.name)}</h3>
        <span class="${statusClass}"><span class="sync-dot"></span>${statusLabel}</span>
      </div>
      <div class="ai-plan"><span>${escapeHtml(sub.planName || "Suscripción activa")}</span>${modelChip}</div>
    `;

    // Medidor principal automático (se adapta a 5h / 24h / 7d según el plan real)
    const complement = 100 - displayedPct;
    const primary = document.createElement("div");
    primary.className = "primary-meter";
    primary.innerHTML = `
      <div class="ring-wrap" role="meter" aria-label="${state.remaining ? "Disponible" : "Usado"}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${displayedPct}">
        <svg class="ring-svg" viewBox="0 0 72 72">
          <circle class="ring-track" cx="36" cy="36" r="${RING_RADIUS}" />
          <circle
            class="ring-progress"
            cx="36"
            cy="36"
            r="${RING_RADIUS}"
            style="stroke:${ringColor};stroke-dasharray:${RING_CIRC.toFixed(1)};stroke-dashoffset:${offset.toFixed(1)}"
          />
        </svg>
        <div class="ring-center">
          <span class="ring-pct">${displayedPct}%</span>
          <span class="ring-unit">${state.remaining ? "libre" : "usado"}</span>
        </div>
      </div>
      <div class="primary-info">
        <div class="window-label-row">
          <span class="window-label">${escapeHtml(mainWin.label)}</span>
          <span class="window-raw">${complement}% ${state.remaining ? "usado" : "disponible"}</span>
        </div>
        <div class="countdown-box">
          <span class="countdown-caption">Reinicio en</span>
          <span class="countdown-value" data-countdown="${escapeHtml(sub.id)}:${picked.mainSlot}">${formatCountdown(mainWin.nextResetAt)}</span>
          <span class="countdown-eta">${formatLocalEta(mainWin.nextResetAt)}</span>
        </div>
      </div>
    `;

    card.append(header, primary);

    // Segunda ventana (solo aparece si el plan realmente tiene 2 ventanas)
    if (subWin) {
      const sPct = calcPct(subWin);
      const secondaryPct = state.remaining ? 100 - sPct : sPct;
      const sColor = getStatusColor(sPct, threshold, sub.accentColor);
      const sec = document.createElement("div");
      sec.className = "secondary-box";
      sec.innerHTML = `
        <div class="secondary-top">
          <span><strong>${escapeHtml(subWin.label)}</strong></span>
          <span style="font-family:var(--font-mono);font-weight:700">${secondaryPct}%</span>
        </div>
        <div class="secondary-bar">
          <div class="secondary-bar-fill" style="width:${secondaryPct}%;background:${sColor}"></div>
        </div>
        <div class="secondary-bottom">
          <span>En <span class="secondary-timer" data-countdown="${escapeHtml(sub.id)}:${picked.subSlot}">${formatCountdown(subWin.nextResetAt)}</span></span>
          <span>${formatLocalEta(subWin.nextResetAt)}</span>
        </div>
      `;
      card.appendChild(sec);
    }

    if (["codex", "claude-code", "gemini"].includes(sub.provider)) {
      card.appendChild(buildTrackingControls(sub, telemetry));
    }
    els.aiGrid.appendChild(card);
  }

  updateSummaryStrip();
}

function buildTrackingControls(sub, telemetry) {
  const footer = document.createElement("div");
  footer.className = "local-telemetry-box";
  const row = document.createElement("div");
  row.className = "local-telemetry-row";
  const enabled = sub.autoTrackLocal !== false;
  const status = document.createElement("span");
  status.textContent = !enabled
    ? "Seguimiento en pausa"
    : telemetry?.detected
    ? formatRelativeAgo(telemetry.lastActivityAt)
    : "Sin datos locales";
  const toggle = document.createElement("button");
  toggle.disabled = els.btnSyncLocal.disabled;
  toggle.type = "button";
  toggle.className = "btn-auto-toggle";
  toggle.textContent = enabled ? "Pausar" : "Reanudar";
  toggle.title = "Controla la lectura local. Las integraciones instaladas se administran por separado.";
  toggle.addEventListener("click", () => syncAllNow("toggle_ai_auto_sync", {
    subscriptionId: sub.id,
    enabled: !enabled,
  }));
  row.append(status, toggle);
  footer.appendChild(row);

  const claude = sub.provider === "claude-code";
  if (!enabled || !telemetry?.detected || (!claude && sub.provider !== "gemini")) return footer;
  const installed = telemetry.bridgeInstalled;
  if (!installed && !claude && telemetry.syncMode === "exact-server") return footer;
  const hint = document.createElement("span");
  hint.className = "local-telemetry-hint";
  hint.textContent = claude
    ? installed ? "Integración statusLine activa" : "Lee las cuotas mediante statusLine de Claude Code."
    : installed ? "Integración AfterModel activa" : "Cuenta las solicitudes mediante AfterModel de Gemini CLI.";
  const button = document.createElement("button");
  button.type = "button";
  button.disabled = els.btnSyncLocal.disabled;
  button.className = installed ? "btn btn-xs btn-bridge-disconnect" : "btn btn-xs btn-bridge-connect";
  button.textContent = installed ? "Quitar integración" : "Activar integración";
  button.addEventListener("click", () => {
    const provider = claude ? "claude" : "gemini";
    const change = claude
      ? installed ? "Se restaurará el statusLine anterior si existe." : "Se guardará el statusLine actual y se activará el de GrowthDock."
      : installed ? "Se quitará el comando AfterModel de GrowthDock." : "Se añadirá un comando AfterModel de PowerShell que registra la hora y el modelo.";
    if (window.confirm(change + "\n\n¿Modificar ~/." + provider + "/settings.json?")) {
      syncAllNow((installed ? "uninstall_" : "install_") + provider + "_bridge");
    }
  });
  footer.append(hint, button);
  return footer;
}

function applyTelemetryList(list) {
  if (!Array.isArray(list)) return;
  state.telemetryByProvider.clear();
  for (const item of list) {
    state.telemetryByProvider.set(item.provider, item);
  }
}

async function syncAllNow(command = "sync_ai_now", args = {}) {
  if (els.btnSyncLocal.disabled) return;
  els.btnSyncLocal.disabled = true;
  els.aiGrid.querySelectorAll(".local-telemetry-box button").forEach((btn) => { btn.disabled = true; });
  els.btnSyncLocal.textContent = "Actualizando…";
  try {
    const res = await invokeCmd(command, args);
    if (res && Array.isArray(res.subscriptions)) {
      state.subscriptions = res.subscriptions;
      applyTelemetryList(res.telemetry);
      renderCards();
    } else {
      const list = await invokeCmd("scan_local_ai_telemetry");
      applyTelemetryList(list);
      renderCards();
    }
  } catch (error) {
    window.alert("No se pudo completar la sincronización.\n" + String(error));
  } finally {
    els.btnSyncLocal.disabled = false;
    els.aiGrid.querySelectorAll(".local-telemetry-box button").forEach((btn) => { btn.disabled = false; });
    els.btnSyncLocal.textContent = "↻ Actualizar";
  }
}

async function tickCountdowns() {
  let anyExpired = false;
  const now = Date.now();

  for (const sub of state.subscriptions) {
    const pEl = document.querySelector(`[data-countdown="${CSS.escape(sub.id)}:primary"]`);
    if (pEl) pEl.textContent = formatCountdown(sub.primaryWindow.nextResetAt);
    if (sub.primaryWindow.autoReset !== false && Date.parse(sub.primaryWindow.nextResetAt) <= now) anyExpired = true;

    if (sub.secondaryWindow) {
      const sEl = document.querySelector(`[data-countdown="${CSS.escape(sub.id)}:secondary"]`);
      if (sEl) sEl.textContent = formatCountdown(sub.secondaryWindow.nextResetAt);
      if (sub.secondaryWindow.autoReset !== false && Date.parse(sub.secondaryWindow.nextResetAt) <= now) anyExpired = true;
    }
  }

  updateSummaryStrip();

  if (anyExpired) {
    state.subscriptions = await invokeCmd("get_subscriptions");
    renderCards();
  }
}

function applyCyberNeonThemeVars(hex) {
  let s = typeof hex === "string" ? hex.trim() : "#22d3ee";
  if (!s.startsWith("#")) s = `#${s}`;
  if (/^#[0-9a-fA-F]{3}$/.test(s)) {
    s = `#${s[1]}${s[1]}${s[2]}${s[2]}${s[3]}${s[3]}`;
  }
  const norm = /^#[0-9a-fA-F]{6}$/.test(s) ? s.toLowerCase() : "#22d3ee";
  const r = parseInt(norm.slice(1, 3), 16);
  const g = parseInt(norm.slice(3, 5), 16);
  const b = parseInt(norm.slice(5, 7), 16);
  const rgb = `${r}, ${g}, ${b}`;
  document.documentElement.style.setProperty("--neon-hex", norm);
  document.documentElement.style.setProperty("--neon-rgb", rgb);
  if (document.body) {
    document.body.style.setProperty("--neon-hex", norm);
    document.body.style.setProperty("--neon-rgb", rgb);
  }
}

async function init() {
  state.config = await invokeCmd("get_app_config");
  state.subscriptions = state.config.subscriptions || [];
  state.pinned = Boolean(state.config.settings?.aiPanelPinned);

  document.body.dataset.theme = state.config.settings?.theme || "obsidian-glass";
  applyCyberNeonThemeVars(state.config.settings?.cyberNeonColor);
  els.btnPin.classList.toggle("active", state.pinned);

  // Solo renderizar si la ventana está visible; si arrancó oculta en segundo plano,
  // evitar repintados WebView2 hasta que el usuario abra el Monitor IA.
  if (!document.hidden) {
    renderCards();
    await syncAllNow();
  } else {
    state.dirty = true;
  }

  for (const button of els.meterModes) {
    button.addEventListener("click", () => {
      state.remaining = button.dataset.meter === "remaining";
      for (const choice of els.meterModes) choice.setAttribute("aria-pressed", String(choice === button));
      renderCards();
    });
  }
  els.btnSyncLocal.addEventListener("click", () => syncAllNow());

  els.btnPin.addEventListener("click", async () => {
    state.pinned = !state.pinned;
    await invokeCmd("set_ai_monitor_pinned", { pinned: state.pinned });
    els.btnPin.classList.toggle("active", state.pinned);
  });

  els.btnHide.addEventListener("click", () => invokeCmd("hide_ai_monitor"));

  await listenEvent("subscriptions-updated", (subs) => {
    if (!Array.isArray(subs)) return;
    state.subscriptions = subs;
    if (document.hidden) {
      state.dirty = true;
      return;
    }
    renderCards();
  });

  await listenEvent("telemetry-updated", (list) => {
    if (document.hidden) {
      if (Array.isArray(list)) {
        state.telemetryByProvider.clear();
        for (const item of list) state.telemetryByProvider.set(item.provider, item);
      }
      state.dirty = true;
      return;
    }
    applyTelemetryList(list);
    renderCards();
  });

  await listenEvent("config-updated", (cfg) => {
    if (!cfg) return;
    state.config = cfg;
    document.body.dataset.theme = cfg.settings?.theme || "obsidian-glass";
    applyCyberNeonThemeVars(cfg.settings?.cyberNeonColor);
    state.pinned = Boolean(cfg.settings?.aiPanelPinned);
    els.btnPin.classList.toggle("active", state.pinned);
  });

  await listenEvent("ai-monitor-opened", async () => {
    state.dirty = false;
    state.config = await invokeCmd("get_app_config");
    state.subscriptions = state.config.subscriptions || [];
    document.body.dataset.theme = state.config.settings?.theme || "obsidian-glass";
    applyCyberNeonThemeVars(state.config.settings?.cyberNeonColor);
    renderCards();
    await syncAllNow();
  });

  document.addEventListener("visibilitychange", () => {
    if (!document.hidden && state.dirty) {
      state.dirty = false;
      renderCards();
    }
  });

  // Las actualizaciones en segundo plano las empuja Rust (cero polling mientras la ventana está oculta)
  setInterval(() => {
    if (!document.hidden) tickCountdowns();
  }, 1000);
}

init();
