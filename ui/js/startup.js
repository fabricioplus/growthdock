// Mantener una salida operativa incluso si falla la carga de un módulo.
(() => {
  const help = document.getElementById("startup-help");
  const message = help.querySelector("span");
  const showFailure = () => {
    if (!document.body.hasAttribute("data-starting")) return;
    clearTimeout(timer);
    message.textContent = "GrowthDock no pudo terminar de iniciar.";
    help.hidden = false;
  };
  // Una respuesta lenta de Windows no significa que el arranque haya fallado.
  const timer = setTimeout(() => { help.hidden = false; }, 3500);
  window.addEventListener("dock-started", () => {
    clearTimeout(timer);
    help.hidden = true;
    delete document.body.dataset.starting;
  }, {once: true});
  window.addEventListener("dock-start-failed", showFailure);
  window.addEventListener("error", event => {
    if (event.target?.tagName === "SCRIPT") showFailure();
  }, true);
  document.getElementById("startup-retry").onclick = () => location.reload();
  const exit = () => window.__TAURI__?.core.invoke("quit_app");
  document.getElementById("startup-exit").onclick = exit;
  document.getElementById("btn-quit-app").onclick = exit;
})();
