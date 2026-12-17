import { portGroups } from "../ui/js/ports.js";
import { mappedShortcut, mouseInput } from "../ui/js/mouse-capture.js";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { accentColor, calcPct, escapeHtml, focusWindows, invokeCmd, resolveDockletTheme } from "../ui/js/bridge.js";

const read = (path) => readFileSync(new URL("../" + path, import.meta.url), "utf8");

test("Los identificadores del dock y el monitor corresponden al HTML", () => {
  for (const [html, js] of [["index", "dock"], ["index", "support"], ["index", "ports"], ["index", "settings"], ["index", "mouse-capture"], ["ai-monitor", "ai-monitor"]]) {
    const page = read("ui/" + html + ".html");
    const ids = [...page.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]);
    assert.equal(new Set(ids).size, ids.length, "Identificadores duplicados en " + html);
    for (const [, id] of read("ui/js/" + js + ".js").matchAll(/getElementById\("([^"]+)"\)/g)) {
      assert.ok(ids.includes(id), "Falta el elemento " + id);
    }
  }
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
  assert.equal(tabs.length, 5);
  assert.equal(tabs.filter(([, , active]) => active === "true").length, 1);
  for (const [, button, , panel] of tabs) {
    assert.ok(html.includes(`id="${panel}" role="tabpanel" aria-labelledby="${button}"`));
  }
});

test("Las llamadas de la interfaz están registradas en Tauri", () => {
  const handlers = read("src-tauri/src/lib.rs").match(/generate_handler!\[([^\]]+)\]/)[1];
  const commands = new Set(handlers.split(",").map((s) => s.trim()));
  const source = read("ui/js/support.js") + read("ui/js/ports.js") + read("ui/js/mouse-capture.js") + read("ui/js/dock.js") + read("ui/js/ai-monitor.js") + read("ui/js/bridge.js");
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

test("Buscar por puerto mantiene el grupo completo sin mezclar los otros proyectos del editor", () => {
  const entries = [
    {pid: 1, groupPid: 1, port: 3000, isDev: true, parentName: "Windsurf"},
    {pid: 2, groupPid: 1, port: 3001, isDev: true, parentName: "Windsurf"},
    {pid: 3, groupPid: 3, port: 3002, isDev: true, parentName: "Windsurf"},
    {pid: 4, port: 3333, isDev: false, serviceName: "Servicio local"},
  ];
  assert.deepEqual(portGroups(entries, false, "3001"), [entries.slice(0,2)]);
  assert.equal(portGroups(entries, false, "Windsurf").length, 2);
  assert.equal(portGroups(entries, false, "servicio").length, 0);
  assert.deepEqual(portGroups(entries, true, "SERVICIO"), [[entries[3]]]);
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
