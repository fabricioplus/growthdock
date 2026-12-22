import {
  accentColor,
  calcPct,
  escapeHtml,
  formatCountdown,
  invokeCmd,
  listenEvent,
  isTauriEnv,
} from "./bridge.js";
import { activeMeters, meterName, meterReading } from "./ai-meters.js";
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
  const reading = meterReading(sub);
  const s = reading.secondaryValid ? sub.secondaryWindow : null;
  if (!reading.primaryValid && s) return {main: s, mainSlot: "secondary", subWin: null};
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
  const items = activeMeters(state.subscriptions);
  const tracked = items.filter(s => meterReading(s).available).length;
  els.sumCount.textContent = `${tracked} / ${items.length}`;
}

function updateSummaryStrip() {
  let soonest = null;
  for (const sub of activeMeters(state.subscriptions)) {
    if (sub.autoTrackLocal === false || !meterReading(sub).available) continue;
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
  if (!activeMeters(state.subscriptions).length) {
    const hint = document.createElement("p");
    hint.className = "no-meters";
    hint.textContent = "Selecciona tus servicios en Ajustes → Medidores IA.";
    els.aiGrid.append(hint);
  }

  for (const sub of activeMeters(state.subscriptions)) {
    const picked = pickPrimaryDisplay(sub);
    const mainWin = picked.main;
    const subWin = picked.subWin;
    const reading = meterReading(sub);
    const mainPct = reading.available && !reading.count ? calcPct(mainWin) : 0;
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
    const statusClass = reading.available && !reading.paused ? "sync-badge mode-exact" : "sync-badge";
    const statusLabel = reading.label;

    const header = document.createElement("div");
    header.className = "ai-card-header";
    header.innerHTML = `
      <div class="ai-identity">
        <div class="ai-logo">${getProviderSvg(sub.provider)}</div>
        <h3 class="ai-name">${escapeHtml(meterName(sub))}</h3>
        <span class="${statusClass}"><span class="sync-dot"></span>${statusLabel}</span>
      </div>
      <div class="ai-plan"><span>${escapeHtml(sub.planName || "Suscripción activa")}</span>${modelChip}</div>
    `;

    if (!reading.available || reading.count) {
      const summary = document.createElement("div");
      summary.className = "meter-placeholder";
      const value = document.createElement("strong");
      value.textContent = reading.count && reading.available ? String(mainWin.used) : "—";
      const hint = document.createElement("span");
      hint.textContent = !reading.available
        ? reading.label === "Vencida" ? "Registra una lectura nueva" : "Esperando la primera lectura"
        : "solicitudes registradas en las últimas 24 h";
      summary.append(value, hint);
      card.append(header, summary, buildTrackingControls(sub, telemetry));
      els.aiGrid.appendChild(card);
      continue;
    }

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

    if (!mainWin.nextResetAt) primary.querySelector(".countdown-box").textContent = "Sin hora de reinicio";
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
      if (!subWin.nextResetAt) sec.querySelector(".secondary-bottom").textContent = "Sin hora de reinicio";
      card.appendChild(sec);
    }

    card.appendChild(buildTrackingControls(sub, telemetry));
    els.aiGrid.appendChild(card);
  }

  updateSummaryStrip();
}

function openReading(sub) {
  const dialog = document.getElementById("google-reading");
  const form = document.getElementById("reading-form");
  const error = document.getElementById("reading-error");
  form.reset();
  error.textContent = "";
  document.getElementById("reading-title").textContent = "Registrar " + meterName(sub);
  document.getElementById("reading-help").textContent = sub.provider === "gemini-chat"
    ? "En Gemini abre Configuración → Límites de uso. Copia uno o ambos porcentajes. Se guardarán como lectura manual."
    : "Copia los porcentajes del grupo Gemini en Antigravity. La siguiente lectura oficial más reciente sustituirá estos datos.";
  document.getElementById("reading-cancel").onclick = () => dialog.close();
  form.onsubmit = async event => {
    event.preventDefault();
    const entries = [];
    const left = document.getElementById("reading-direction").value === "left";
    for (const hours of [5, 168]) {
      const raw = document.getElementById("reading-" + hours).value.trim();
      const reset = document.getElementById("reset-" + hours).value;
      if (!raw && !reset) continue;
      const match = /^(\d{1,3}(?:[.,]\d+)?)\s*%?$/.exec(raw);
      const pct = match && Number(match[1].replace(",", "."));
      if (pct === null || pct > 100) {
        error.textContent = "Introduce un porcentaje de 0 a 100 para cada periodo elegido.";
        return;
      }
      if (reset && !(Date.parse(reset) > Date.now())) {
        error.textContent = "El reinicio debe estar en el futuro.";
        return;
      }
      entries.push({hours, used: left ? 100 - pct : pct, reset: reset ? new Date(reset).toISOString() : null});
    }
    if (!entries.length) {
      error.textContent = "Introduce al menos un porcentaje.";
      return;
    }
    if (await syncAllNow("record_google_quota", {provider: sub.provider, entries})) dialog.close();
  };
  dialog.showModal();
}

function buildTrackingControls(sub, telemetry) {
  const footer = document.createElement("div");
  footer.className = "local-telemetry-box";
  const row = document.createElement("div");
  row.className = "local-telemetry-row";
  const enabled = sub.autoTrackLocal !== false;
  const status = document.createElement("span");
  status.textContent = !enabled ? "Seguimiento en pausa"
    : sub.measuredAt ? formatRelativeAgo(sub.measuredAt)
    : meterReading(sub).available ? "Última lectura guardada" : "Sin lectura";
  row.append(status);
  footer.appendChild(row);
  function action(parent, label, onClick) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = label;
    button.className = parent === row ? "btn-auto-toggle" : "btn btn-xs btn-bridge-connect";
    button.disabled = els.btnSyncLocal.disabled;
    button.addEventListener("click", onClick);
    parent.appendChild(button);
  }
  const provider = sub.provider;
  if (provider !== "gemini-chat") {
    action(row, enabled ? "Pausar" : "Reanudar", () => syncAllNow("toggle_ai_auto_sync", {
      subscriptionId: sub.id, enabled: !enabled,
    }));
  }
  if (!enabled) return footer;
  const hint = document.createElement("span");
  hint.className = "local-telemetry-hint";
  footer.appendChild(hint);
  if (provider === "gemini-chat") {
    hint.textContent = "Consulta Configuración → Límites de uso en Gemini y registra el porcentaje que ves.";
    action(footer, "Abrir Gemini", () => {
      const target = "https://gemini.google.com/app";
      if (!isTauriEnv()) return window.open(target, "_blank", "noopener,noreferrer");
      invokeCmd("launch_dock_item", {target, args:null}).catch(e => window.alert(String(e)));
    });
    action(footer, "Registrar cuota", () => openReading(sub));
    return footer;
  }
  const installed = Boolean(telemetry?.bridgeInstalled);
  const spec = {
    "claude-code": ["Claude Code", "~/.claude/settings.json", "statusLine", "Muestra el uso en Claude Code y lo comunica al dock."],
    codex: ["Codex", "~/.codex/config.toml o la ruta definida en CODEX_HOME", "la barra de Codex", "El dock lee la sesión. La barra de Codex indica lo disponible en 5 h y 7 días."],
    antigravity: ["Antigravity", "~/.gemini/antigravity-cli/settings.json", "statusLine", "Cuota de los modelos Gemini. Sin integración, Actualizar intenta consultar agy."],
    gemini: ["Gemini CLI", "~/.gemini/settings.json", "AfterModel", "Registra hora y modelo. Cada llamada se cuenta por separado."],
  }[provider];
  if (!spec) return footer;
  const [name, path, feature, description] = spec;
  hint.textContent = provider === "antigravity" && installed
    ? "statusLine activo. La terminal comparte las cuotas de Gemini con el dock."
    : (installed ? (provider === "codex" ? "Barra activa. " : feature + " activo. ") : "") + description;
  action(footer, provider === "codex" ? (installed ? "Quitar de la terminal" : "Mostrar en la terminal")
    : installed ? "Quitar integración" : "Conectar " + name, () => {
    const message = provider === "codex"
      ? installed ? "Se quitarán solo los campos añadidos por GrowthDock." : "Se añadirán las cuotas de 5 horas y 7 días. Conserva tus otros campos. Vuelve a abrir Codex para verlas."
      : installed ? "Se quitará la integración de GrowthDock." : "Se activará " + feature + " de GrowthDock. Vuelve a abrir " + name + " para aplicarlo.";
    if (!window.confirm(message + "\n\n¿Modificar " + path + "?")) return;
    if (provider === "codex" || provider === "antigravity") {
      syncAllNow("configure_ai_integration", {provider, enabled: !installed});
    } else {
      syncAllNow((installed ? "uninstall_" : "install_") + (provider === "claude-code" ? "claude" : "gemini") + "_bridge");
    }
  });
  if (provider === "antigravity") action(footer, "Registrar sin CLI", () => openReading(sub));
  return footer;
}

function applyTelemetryList(list) {
  if (!Array.isArray(list)) return;
  state.telemetryByProvider.clear();
  for (const item of list) {
    state.telemetryByProvider.set(item.provider, item);
  }
}

async function syncAllNow(command = "sync_ai_now", args = {manual: false}) {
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
    return true;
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

  for (const sub of activeMeters(state.subscriptions)) {
    const pEl = document.querySelector(`[data-countdown="${CSS.escape(sub.id)}:primary"]`);
    if (pEl && sub.primaryWindow.autoReset === false && Date.parse(sub.primaryWindow.nextResetAt) <= now) {
      renderCards();
      return;
    }
    if (pEl) pEl.textContent = formatCountdown(sub.primaryWindow.nextResetAt);
    if (sub.primaryWindow.autoReset !== false && Date.parse(sub.primaryWindow.nextResetAt) <= now) anyExpired = true;

    if (sub.secondaryWindow) {
      const sEl = document.querySelector(`[data-countdown="${CSS.escape(sub.id)}:secondary"]`);
      if (sEl && sub.secondaryWindow.autoReset === false && Date.parse(sub.secondaryWindow.nextResetAt) <= now) {
        renderCards();
        return;
      }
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
  els.btnSyncLocal.addEventListener("click", () => syncAllNow("sync_ai_now", {manual: true}));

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
