import { invokeCmd, isTauriEnv } from "./bridge.js";

const links = {
  author: "https://github.com/fabricioplus",
  source: "https://github.com/fabricioplus/growthdock",
  kofi: "https://ko-fi.com/L3Q421O7ZW",
  issue: "https://github.com/fabricioplus/growthdock/issues/new",
};

export function setupSupport(toast) {
  const version = document.getElementById("dock-version");
  const actualVersion = isTauriEnv() ? window.__TAURI__.app.getVersion() : Promise.resolve("0.1.4");
  actualVersion.then(v => { version.textContent = "v" + v; }).catch(() => {});
  for (const button of document.querySelectorAll("[data-project-link]")) {
    button.addEventListener("click", async () => {
      const target = links[button.dataset.projectLink];
      if (!target) return;
      if (!isTauriEnv()) return window.open(target, "_blank", "noopener,noreferrer");
      try { await invokeCmd("launch_dock_item", {target, args: null}); }
      catch (error) { toast(String(error)); }
    });
  }
  const toggle = document.getElementById("desktop-icons");
  const help = document.getElementById("desktop-help");
  let hidden = null;
  async function desktop(request = null) {
    toggle.disabled = true;
    try {
      hidden = await invokeCmd("desktop_icons", {hidden: request});
      toggle.textContent = hidden ? "Mostrar iconos" : "Ocultar iconos";
      help.textContent = "El cambio es inmediato. Conserva los archivos y accesos directos.";
    } catch (error) {
      hidden = null;
      toggle.textContent = "Volver a consultar";
      help.textContent = String(error);
    } finally { toggle.disabled = false; }
  }
  document.getElementById("tab-behavior").addEventListener("click", () => desktop());
  toggle.addEventListener("click", () => desktop(hidden === null ? null : !hidden));
}

export function setupDiagnostics(els, toast) {
  const toggle = document.getElementById("diagnostics-enabled");
  const note = document.getElementById("diagnostics-hint");
  const copy = document.getElementById("btn-copy-logs");
  const clear = document.getElementById("btn-clear-logs");
  const refresh = document.getElementById("btn-refresh-logs");
  let busy = false;

  async function load(cmd = "get_diagnostic_logs", args = {}) {
    if (busy) return;
    busy = true;
    for (const el of [toggle, copy, clear, refresh]) el.disabled = true;
    try {
      const snap = await invokeCmd(cmd, args);
      toggle.checked = snap.enabled;
      note.textContent = snap.enabled
        ? "Registro activo hasta que lo desactives. El informe excluye cuentas, rutas y títulos de ventanas."
        : "Registro desactivado. Los eventos anteriores se conservan hasta que pulses Limpiar.";
      els.diagTaskbarStatus.textContent = "GrowthDock " + snap.version + " · " + snap.taskbarSummary;
      els.diagLogsView.textContent = snap.entries.join("\n") || "Sin eventos para compartir.";
      els.diagLogsView.scrollTop = els.diagLogsView.scrollHeight;
      if (cmd === "clear_diagnostic_logs") toast("Registro borrado");
    } catch (error) {
      if (cmd === "set_diagnostics_enabled") toggle.checked = !args.enabled;
      note.textContent = String(error);
    } finally {
      busy = false;
      for (const el of [toggle, copy, clear, refresh]) el.disabled = false;
    }
  }

  toggle.addEventListener("change", () => load("set_diagnostics_enabled", {enabled: toggle.checked}));
  refresh.addEventListener("click", () => load());
  clear.addEventListener("click", () => load("clear_diagnostic_logs"));
  copy.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(els.diagTaskbarStatus.textContent + "\n\n" + els.diagLogsView.textContent);
      toast("Informe copiado. Revísalo antes de compartirlo.");
    } catch { toast("Selecciona el informe para copiarlo manualmente."); }
  });
  document.getElementById("btn-open-logs-dir").addEventListener("click", async () => {
    try { await invokeCmd("open_logs_folder"); }
    catch (error) { toast(String(error)); }
  });
  return () => load();
}
