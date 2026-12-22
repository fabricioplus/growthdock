import { arrowStep, moved, orderRunning } from "../ui/js/icon-order.js";
import { portGroups, stopTargets } from "../ui/js/ports.js";
import { describePowerPlans } from "../ui/js/power-plans.js";
import { mappedShortcut, mouseInput } from "../ui/js/mouse-capture.js";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { accentColor, calcPct, escapeHtml, focusWindows, invokeCmd, resolveDockletTheme } from "../ui/js/bridge.js";

const read = (path) => readFileSync(new URL("../" + path, import.meta.url), "utf8");

test("Los identificadores del dock y el monitor corresponden al HTML", () => {
  for (const [html, js] of [["index", "dock"], ["index", "support"], ["index", "ports"], ["index", "settings"], ["index", "mouse-capture"], ["index", "icon-order"], ["index", "startup"], ["ai-monitor", "ai-monitor"]]) {
    const page = read("ui/" + html + ".html");
    const ids = [...page.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]);
    assert.equal(new Set(ids).size, ids.length, "Identificadores duplicados en " + html);
    for (const [, id] of read("ui/js/" + js + ".js").matchAll(/getElementById\("([^"]+)"\)/g)) {
      assert.ok(ids.includes(id), "Falta el elemento " + id);
    }
  }
});

test("El monitor de IA reserva la consulta manual al botón Actualizar", async () => {
  const js = read("ui/js/ai-monitor.js");
  const listeners = {};
  const calls = [];
  const button = {
    disabled: false,
    addEventListener: (event, handler) => { listeners[event] = handler; },
    classList: {toggle() {}},
  };
  const code = js.slice(js.indexOf("async function syncAllNow("), js.indexOf("async function tickCountdowns("))
    + js.slice(js.indexOf("async function init()"), js.lastIndexOf("init();"));
  const init = runInNewContext(code + "\ninit", {
    state: {},
    els: {
      btnSyncLocal: button, meterModes: [], aiGrid: {querySelectorAll: () => []},
      btnPin: {...button, addEventListener() {}}, btnHide: {addEventListener() {}},
    },
    document: {hidden: false, body: {dataset: {}}, addEventListener() {}},
    invokeCmd: async (cmd, args) => {
      if (cmd === "sync_ai_now") calls.push(args.manual);
      return {settings: {}, subscriptions: [], telemetry: []};
    },
    listenEvent: async (event, handler) => { listeners[event] = handler; },
    applyCyberNeonThemeVars() {}, renderCards() {}, applyTelemetryList() {}, setInterval() {},
  });
  await init();
  await listeners["ai-monitor-opened"]();
  await listeners.click();
  assert.deepEqual(calls, [false, false, true]);
  assert.equal(button.disabled, false);
});

test("Los planes de Windows conservan el color al renombrarse y las copias reciben otro", () => {
  const plans = describePowerPlans([
    {guid: "381B4222-F694-41F0-9685-FF5BB260DF2E", name: "Mi plan"},
    {guid: "a1841308-3541-4fab-bc81-f71556f20b4a", name: "Perfil A"},
    {guid: "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c", name: "Perfil B"},
    {guid: "11aabbcc-3541-4fab-bc81-f71556f20b4a", name: "Alto rendimiento", active: true},
  ]);
  assert.deepEqual(plans.map(p => p.level), ["balanced", "saver", "performance", "custom"]);
  assert.deepEqual(plans.slice(0, 3).map(p => p.fill), [60, 30, 100]);
  assert.ok(plans[3].color);
  assert.equal(plans[3].label, "Alto rendimiento");
  assert.equal(plans[3].active, true);
});

test("Perfiles adicionales con prefijos iguales conservan colores distintos al cambiar el activo o el orden", () => {
  const plans = Array.from({length: 10}, (_, i) => ({
    guid: `caa51d00-3541-4fab-bc81-f71556f20b4${i}`, name: "Plan " + i, active: i === 0,
  }));
  const colors = list => describePowerPlans(list).map(p => p.color);
  const before = colors(plans);
  assert.equal(new Set(before).size, plans.length);
  assert.deepEqual(colors(plans.map((p, i) => ({...p, active: i === 2})).reverse()), before.reverse());
  assert.deepEqual(describePowerPlans([]), []);
});

test("El orden respeta separadores, límites y el eje del dock", () => {
  const original = ["A", "separador", "B", "C"];
  const next = moved(original, 0, 2);
  assert.deepEqual(next, ["separador", "B", "A", "C"]);
  assert.deepEqual(moved(next, 2, 0), original);
  assert.equal(moved(original, 0, -1), original);
  assert.equal(moved(original, 3, 4), original);
  assert.equal(moved(original, 1, 1), original);
  for (const vertical of [true, false]) {
    assert.equal(arrowStep("ArrowLeft", vertical), vertical ? 0 : -1);
    assert.equal(arrowStep("ArrowRight", vertical), vertical ? 0 : 1);
    assert.equal(arrowStep("ArrowUp", vertical), vertical ? -1 : 0);
    assert.equal(arrowStep("ArrowDown", vertical), vertical ? 1 : 0);
    assert.equal(arrowStep("Enter", vertical), 0);
  }
});

test("Las apps abiertas respetan el orden manual después de cambiar el foco", () => {
  const active = ["D", "A", "E", "B"].map(key => ({key}));
  assert.deepEqual(orderRunning(active, ["B", "C", "A"]).map(e => e.key), ["B", "A", "D", "E"]);
  assert.deepEqual(orderRunning([], ["B", "C", "A"]), []);
});

test("Detectar botón omite los clics principales y reconoce botones extendidos", () => {
  assert.deepEqual(Array.from({length: 8}, (_, n) => mouseInput(n)),
    [undefined, "middle", undefined, "back", "forward", "button6", "button7", "button8"]);
  const page = read("ui/index.html");
  for (const n of [1, 3, 4, 5, 6, 7]) {
    assert.ok(page.includes(`value="${mouseInput(n)}"`));
  }
});

test("Un botón programable puede emitir un atajo sin reservar letras al escribir", () => {
  for (let n = 1; n <= 24; n++) {
    assert.equal(mappedShortcut({ key: "F" + n }), n === 12 ? "" : "F" + n);
  }
  assert.equal(mappedShortcut({key: "Alt"}), null);
  assert.equal(mappedShortcut({key: "F15", repeat: true}), null);
  assert.equal(mappedShortcut({key: "a", code: "KeyA"}), "");
  assert.equal(mappedShortcut({code: "KeyD", ctrlKey: true, altKey: true}), "Ctrl+Alt+D");
  assert.equal(mappedShortcut({code: "Space", shiftKey: true, metaKey: true}), "Shift+Win+Space");
});

test("Cada sección de ajustes tiene su panel y un único tab activo", () => {
  const html = read("ui/index.html").split('id="settings-modal"')[1].split("</form>")[0];
  const tabs = [...html.matchAll(/id="(tab-[^"]+)" role="tab" aria-selected="(true|false)"[^>]+aria-controls="([^"]+)"/g)];
  assert.equal(tabs.length, 6);
  assert.equal(tabs.filter(([, , active]) => active === "true").length, 1);
  for (const [, button, , panel] of tabs) {
    assert.ok(html.includes(`id="${panel}" role="tabpanel" aria-labelledby="${button}"`));
  }
});

test("Las llamadas de la interfaz están registradas en Tauri", () => {
  const handlers = read("src-tauri/src/lib.rs").match(/generate_handler!\[([^\]]+)\]/)[1];
  const commands = new Set(handlers.split(",").map((s) => s.trim()));
  const source = read("ui/js/support.js") + read("ui/js/ports.js") + read("ui/js/mouse-capture.js") + read("ui/js/icon-order.js") + read("ui/js/dock.js") + read("ui/js/ai-monitor.js") + read("ui/js/bridge.js");
  for (const [, cmd] of source.matchAll(/(?:invokeCmd|syncAllNow)\("([^"]+)"/g)) {
    assert.ok(commands.has(cmd), "Falta el comando " + cmd);
  }
  for (const provider of ["claude", "gemini"]) {
    assert.ok(commands.has("install_" + provider + "_bridge"));
    assert.ok(commands.has("uninstall_" + provider + "_bridge"));
  }
});

test("Los títulos externos se muestran como texto y los colores se validan", () => {
  assert.equal(escapeHtml('<Plan "A" & B>'), "&lt;Plan &quot;A&quot; &amp; B&gt;");
  assert.equal(escapeHtml("L'éditeur"), "L&#39;éditeur");
  assert.equal(accentColor("#10d7a0"), "#10d7a0");
  assert.equal(accentColor("red;display:none"), "#38bdf8");
  assert.equal(calcPct({ used: 5, limit: 0 }), 0);
  assert.equal(calcPct({ used: 110, limit: 100 }), 100);
});

test("La vista previa permite pausar, reanudar y retirar integraciones", async () => {
  const storage = new Map();
  globalThis.window = {};
  globalThis.localStorage = {
    getItem: (key) => storage.get(key),
    setItem: (key, value) => storage.set(key, value),
  };
  const cfg = await invokeCmd("get_app_config");
  await invokeCmd("save_settings", { settings: { ...cfg.settings, meteumApiKey: "example-test" } });
  assert.equal((await invokeCmd("get_app_config")).settings.meteumApiKey, "");
  const codex = cfg.subscriptions.find((s) => s.provider === "codex");
  for (const enabled of [false, true]) {
    await invokeCmd("toggle_ai_auto_sync", { subscriptionId: codex.id, enabled });
    const { telemetry } = await invokeCmd("sync_ai_now");
    assert.equal(telemetry.some((t) => t.provider === "codex"), enabled);
  }
  const all = cfg.subscriptions.map(s => s.provider);
  assert.deepEqual(all.sort(), ["antigravity", "claude-code", "codex", "gemini", "gemini-chat"]);
  await invokeCmd("save_settings", {settings: cfg.settings, aiProviders: ["codex"]});
  assert.deepEqual((await invokeCmd("scan_local_ai_telemetry")).map(t=>t.provider), ["codex"]);
  await invokeCmd("save_settings", {settings: cfg.settings, aiProviders: all});
  for (const [key, provider] of [["claude", "claude-code"], ["gemini", "gemini"]]) {
    for (const action of ["install", "uninstall"]) {
      const { telemetry } = await invokeCmd(action + "_" + key + "_bridge");
      assert.equal(telemetry.find((t) => t.provider === provider).bridgeInstalled, action === "install");
    }
  }
});

test("Los indicadores siguen los iconos elegidos y respetan el modo original", () => {
  for (const icons of ["minimal-dark", "minimal-white", "pixel-art", "neon-glow", "dashboard-color"]) {
    assert.equal(resolveDockletTheme("nexus-dark", icons), icons);
    assert.equal(resolveDockletTheme("minimal-mono", icons, "original"), "original");
  }
  for (const theme of ["minimal-outline", "minimal-mono"]) {
    assert.equal(resolveDockletTheme(theme, "original", "follow-icons"), "minimal-white");
    assert.equal(resolveDockletTheme(theme, "minimal-dark", "follow-icons"), "minimal-dark");
  }
  assert.equal(resolveDockletTheme("obsidian-glass", "original"), "original");
});

test("Una fila pide activar su HWND y solo el icono individual puede minimizar", async (t) => {
  const requests = [];
  const original = globalThis.window;
  t.after(() => { globalThis.window = original; });
  globalThis.window = { __TAURI__: { core: { invoke: (cmd, args) => requests.push([cmd, args]) } } };
  const a = { hwnd: 120, pid: 32, ownerPid: 42, isForeground: true };
  const b = { hwnd: 220, pid: 42 };
  await focusWindows([a]);
  await focusWindows([b], true);
  await focusWindows([a, b], true);
  assert.deepEqual(requests, [
    ["focus_window", { windows: [{ hwnd: 120, ownerPid: 42 }], toggle: false }],
    ["focus_window", { windows: [{ hwnd: 220, ownerPid: 42 }], toggle: true }],
    ["focus_window", { windows: [{ hwnd: 120, ownerPid: 42 }, { hwnd: 220, ownerPid: 42 }], toggle: false }],
  ]);
});

test("El selector simulado restaura y recorre varias sesiones sin alternar solo entre dos", async () => {
  const group = (await invokeCmd("get_running_windows")).filter((w) => w.pid === 4410);
  assert.equal(group.length, 3);
  const chosen = group.find((w) => w.isMinimized);
  await focusWindows([chosen]);
  await focusWindows([chosen]);
  assert.equal(chosen.isMinimized, false);
  assert.equal(chosen.isForeground, true);

  const visited = new Set();
  for (let i = 0; i < group.length; i++) {
    group.sort((a, b) => Number(b.isForeground) - Number(a.isForeground));
    await focusWindows(group, true);
    visited.add(group.find((w) => w.isForeground).hwnd);
  }
  assert.equal(visited.size, group.length);
  await focusWindows([chosen], true);
  assert.equal(chosen.isMinimized, true);
  await assert.rejects(focusWindows([{ ...chosen, pid: 0 }]), /ya no está disponible/);
});

test("Una fila por proceso, filtro preciso y cierre individual por defecto", () => {
  const entries = [
    {pid: 11, groupPid: 11, port: 3000, isDev: true, parentName: "Windsurf"},
    {pid: 11, groupPid: 11, port: 3002, isDev: true, parentName: "Windsurf"},
    {pid: 12, groupPid: 11, port: 3001, isDev: true, parentName: "Windsurf"},
    {pid: 13, groupPid: 13, port: 3003, isDev: true, parentName: "Windsurf"},
    {pid: 14, port: 3333, isDev: false, serviceName: "Servicio local"},
  ].map(e => ({...e, canStop: true, startedAt: "100"}));
  const one = portGroups(entries, false, "3002");
  assert.deepEqual(one, [entries.slice(0,2)]);
  assert.deepEqual(stopTargets(one[0], entries), entries.slice(0,2));
  assert.deepEqual(stopTargets(one[0], entries, true), entries.slice(0,3));
  entries[2].canStop = false;
  assert.deepEqual(stopTargets(one[0], entries, true), entries.slice(0,2));
  assert.equal(portGroups(entries, false, "Windsurf").length, 3);
  assert.equal(portGroups(entries, false, "servicio").length, 0);
  assert.deepEqual(portGroups(entries, true, "SERVICIO"), [[entries[4]]]);
});

test("El diagnóstico se activa a petición, se puede limpiar y se mantiene separado del escritorio", async () => {
  const storage = new Map();
  globalThis.window = {};
  globalThis.localStorage = {getItem: k => storage.get(k), setItem: (k,v) => storage.set(k,v)};
  assert.equal((await invokeCmd("get_diagnostic_logs")).enabled, false);
  assert.equal((await invokeCmd("set_diagnostics_enabled", {enabled:true})).enabled, true);
  assert.equal((await invokeCmd("clear_diagnostic_logs")).entries.length, 0);
  assert.equal(await invokeCmd("desktop_icons", {hidden:true}), true);
  assert.equal(await invokeCmd("desktop_icons", {hidden:null}), true);
  assert.equal(await invokeCmd("desktop_icons", {hidden:false}), false);
  assert.equal((await invokeCmd("get_diagnostic_logs")).enabled, true);
  assert.equal((await invokeCmd("set_diagnostics_enabled", {enabled:false})).enabled, false);
});

test("La versión y el enlace de apoyo corresponden al proyecto", () => {
  const config = JSON.parse(read("src-tauri/tauri.conf.json"));
  assert.ok(read("ui/js/support.js").includes("https://ko-fi.com/L3Q421O7ZW"));
  assert.match(read("ui/js/support.js"), /app\.getVersion\(\)/);
  assert.ok(read("ui/js/support.js").includes(config.version));
});

test("Los accesos de Ajustes conservan sus iconos y destinos", () => {
  const header = read("ui/index.html").match(/<nav class="project-links"[\s\S]*?<\/nav>/)[0];
  const buttons = [...header.matchAll(/<button [^>]*data-project-link="([^"]+)"[^>]*>([\s\S]*?)<\/button>/g)];
  const label = html => html.replace(/<[^>]+>/g, "").trim();
  assert.deepEqual(buttons.map(([, key, body]) => [key, label(body)]), [
    ["source", "GrowthDock"], ["author", "F+"], ["kofi", ""],
  ]);
  const [repo, profile, coffee] = buttons.map(match => match[0]);
  assert.match(repo, /id="project-github-mark"[\s\S]*<\/svg>\s*GrowthDock\s*<svg /);
  assert.match(profile, /href="#project-github-mark"/);
  assert.match(coffee, /<svg /);
  assert.match(coffee, /aria-label="[^"]*Ko-fi"/);
  assert.match(coffee, /data-tooltip="apoya el proyecto"/);
  const support = read("ui/js/support.js");
  assert.ok(support.includes('author: "https://github.com/fabricioplus"'));
  assert.ok(support.includes('source: "https://github.com/fabricioplus/growthdock"'));
});

test("El temporizador indica la hora local y solo marca duraciones coincidentes", () => {
  const js = read("ui/js/dock.js");
  const start = js.indexOf("function updatePowerDue(");
  const end = js.indexOf("function renderPowerTimerStatus(", start);
  assert.ok(start >= 0 && end > start);
  const chips = [10, 30].map(presetMin => ({
    dataset: {presetMin: String(presetMin)},
    setAttribute(attr, value) { this[attr] = value; },
  }));
  const els = {
    powerMinutes: {valueAsNumber: 30, validity: {valid: true}},
    powerDue: {value: ""},
    powerTimerForm: {querySelectorAll: () => chips},
  };
  const {updatePowerDue, updatePowerPreview} = runInNewContext(
    js.slice(start, end) + "\n({updatePowerDue, updatePowerPreview})", {els, Date}
  );
  const now = new Date(2026, 11, 31, 23, 40);
  updatePowerPreview();
  assert.deepEqual(chips.map(c => c["aria-pressed"]), ["false", "true"]);
  updatePowerDue(now);
  assert.equal(els.powerDue.value, "Mañana a las 00:10");
  els.powerMinutes.valueAsNumber = 17;
  updatePowerPreview();
  assert.deepEqual(chips.map(c => c["aria-pressed"]), ["false", "false"]);
  updatePowerDue(now);
  assert.equal(els.powerDue.value, "Hoy a las 23:57");
  els.powerMinutes.validity.valid = false;
  updatePowerDue(now);
  assert.equal(els.powerDue.value, "De 1 a 1440 min");
});

test("El modal espera el tamaño físico estable y no aparece con un tamaño intermedio", async () => {
  const js = read("ui/js/dock.js");
  const start = js.indexOf("function waitViewportForModalMode(");
  const end = js.indexOf("let overlayChanging", start);
  assert.ok(start >= 0 && end > start);
  for (const scale of [1, 1.25, 1.5]) {
    const viewport = { devicePixelRatio: scale, innerWidth: 1600, innerHeight: 412 };
    const frames = [480, 620, 620, 900, 740, 900, 900];
    let tick = 0;
    const wait = runInNewContext(js.slice(start, end) + "\nwaitViewportForModalMode", {
      window: viewport,
      setTimeout, clearTimeout, cancelAnimationFrame() {},
      requestAnimationFrame(callback) {
        assert.ok(tick < frames.length);
        viewport.innerHeight = frames[tick++];
        callback();
      },
    });
    await wait([1600 * scale, 900 * scale]);
    assert.equal(tick, frames.length);
  }
  assert.doesNotMatch(read("ui/css/dock.css"), /modalCardIn/);
});

function modalHarness(viewport, native) {
  const js = read("ui/js/dock.js");
  const code = js.slice(js.indexOf("function waitViewportForModalMode("), js.indexOf("async function openSettingsModal("));
  const calls = [];
  const errors = [];
  const state = {modalOpen: false, pointer: {active: true}};
  const dataset = {};
  let timeout, cancelled = false;
  const toggle = runInNewContext(code + "\nsetModalOverlay", {
    window: viewport, state, document: {body: {dataset}},
    async invokeCmd(cmd, {active}) {
      assert.equal(cmd, "set_modal_overlay_mode");
      calls.push(active);
      return native(active);
    },
    computeAdaptiveSizes() {}, syncHitRect() {},
    showToast: message => errors.push(message),
    requestAnimationFrame: () => 5,
    cancelAnimationFrame: id => { cancelled = id === 5; },
    setTimeout: fn => { timeout = fn; },
    clearTimeout: () => { timeout = null; },
  });
  return {toggle, calls, state, dataset, errors, expire: () => timeout(), cancelled: () => cancelled};
}

test("El recorte del dock permite abrir y cerrar con un área útil distinta de la pantalla", async () => {
  for (const scale of [1, 1.25, 1.5, 1.75, 2]) {
    const viewport = {devicePixelRatio: scale, innerWidth: Math.round(3440 / scale), innerHeight: Math.round(1387 / scale)};
    const panel = modalHarness(viewport, () => ({size: [3440, 1440], resized: false}));
    for (let i = 0; i < 3; i++) {
      assert.equal(await panel.toggle(true), true);
      assert.equal(panel.state.modalOpen, true);
      assert.equal(await panel.toggle(false), true);
      assert.equal(panel.state.modalOpen, false);
    }
    assert.deepEqual(panel.calls, [true, false, true, false, true, false]);
    assert.deepEqual(panel.errors, []);
    assert.deepEqual(panel.dataset, {});
  }
});

test("Un cambio real de tamaño termina aunque WebView2 pause los fotogramas", async () => {
  const viewport = {devicePixelRatio: 1.25, innerWidth: 1280, innerHeight: 428};
  const panel = modalHarness(viewport, active => ({size: [1600, 900], resized: active}));
  const opening = panel.toggle(true);
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(panel.dataset.modalTransition, "true");
  viewport.innerHeight = 713;
  panel.expire();
  assert.equal(await opening, true);
  assert.equal(panel.cancelled(), true);
  assert.equal(await panel.toggle(false), true);
  assert.deepEqual(panel.calls, [true, false]);
  assert.deepEqual(panel.errors, []);
  assert.deepEqual(panel.dataset, {});
});

test("Un área vacía no deja una capa invisible que capture clics", async () => {
  const viewport = {devicePixelRatio: 1, innerWidth: 0, innerHeight: 0};
  const panel = modalHarness(viewport, () => ({size: [3440, 1440], resized: false}));
  const opening = panel.toggle(true);
  await new Promise(resolve => setImmediate(resolve));
  panel.expire();
  assert.equal(await opening, false);
  assert.deepEqual(panel.calls, [true, false]);
  assert.equal(panel.state.modalOpen, false);
  assert.deepEqual(panel.dataset, {});
  assert.equal(panel.errors.length, 1);
  viewport.innerWidth = 3440;
  viewport.innerHeight = 1440;
  assert.equal(await panel.toggle(true), true);
});

test("Si falla la región nativa se devuelve el control al dock y se permite reintentar", async () => {
  let fail = true;
  const panel = modalHarness({innerWidth: 1536, innerHeight: 864}, active => {
    if (active && fail) throw new Error("Región no disponible");
    return {size: [1920, 1080], resized: false};
  });
  assert.equal(await panel.toggle(true), false);
  assert.deepEqual(panel.calls, [true, false]);
  assert.match(panel.errors[0], /Región no disponible/);
  assert.equal(panel.state.modalOpen, false);
  assert.deepEqual(panel.dataset, {});
  fail = false;
  assert.equal(await panel.toggle(true), true);
});

test("Terminales carga los datos antes de abrir y descarta las respuestas canceladas", async () => {
  const js = read("ui/js/dock.js");
  const prepare = js.slice(js.indexOf("let overlayChanging"), js.indexOf("async function setModalOverlay("));
  const open = js.slice(js.indexOf("function openDevPortsModal("), js.indexOf("async function closeDevPortsModal("));
  const frames = [];
  const requests = [];
  const state = {modalOpen: false};
  const trigger = {
    setAttribute() { this.busy = true; },
    removeAttribute() { this.busy = false; },
  };
  const env = {
    state,
    els: {
      devPortsDocklet: trigger,
      devPortsSearch: {},
      devPortsModal: {classList: {add: () => frames.push("visible")}},
    },
    document: {getElementById: () => ({})},
    closeSessionsPopover() {},
    invokeCmd: (cmd, args) => {
      assert.equal(cmd, "list_dev_ports");
      assert.equal(args.details, true);
      return new Promise((resolve, reject) => requests.push({resolve, reject}));
    },
    renderDevPortsDocklet() {},
    renderDevPortsModal() { frames.push("filas"); },
    setModalOverlay: async () => { frames.push("región"); return true; },
    showToast: error => frames.push(error),
  };
  const {start, cancel} = runInNewContext(
    prepare + "\nlet portRequest = 0;\n" + open + "\n({start: openDevPortsModal, cancel: cancelPendingPanel})",
    env
  );
  const stale = start();
  await start();
  assert.equal(requests.length, 1, "un segundo clic no duplica la consulta");
  assert.equal(trigger.busy, true);
  assert.deepEqual(frames, []);
  cancel();
  assert.equal(trigger.busy, false);
  const current = start();
  requests[1].resolve([{pid: 101}]);
  await current;
  requests[0].resolve([{pid: 99}]);
  await stale;
  assert.equal(state.devPorts[0].pid, 101);
  assert.deepEqual(frames, ["filas", "región", "visible"]);
  const failure = start();
  requests[2].reject("Error al consultar puertos");
  await failure;
  assert.equal(trigger.busy, false);
  assert.equal(frames.at(-1), "Error al consultar puertos");
});

test("Un panel de Energía o Terminales no altera los discos activos durante la actualización", () => {
  const js = read("ui/js/dock.js");
  let preferences = false;
  const renders = [];
  const update = runInNewContext(
    js.slice(js.indexOf("function renderDiskMetrics("), js.indexOf("async function loadAvailableDisks(")) + "\nrenderDiskMetrics",
    {
      state: {modalOpen: true, draftSelectedDisks: ["D:"], config: {settings: {selectedDisks: ["C:"], showDiskDocklet: true}}},
      els: {settingsModal: {classList: {contains: () => preferences}}},
      document: {getElementById: () => ({checked: false})},
      renderSelectedDisksInDock: (selection, visible) => renders.push([selection, visible]),
    }
  );
  update();
  preferences = true;
  update();
  assert.deepEqual(renders, [[["C:"], true], [["D:"], false]]);
});
