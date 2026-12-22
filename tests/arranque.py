"""Prueba sin red del arranque, con los comandos nativos simulados en Chromium."""
import json

from playwright.sync_api import sync_playwright

from iconos import ORIGIN, files

# El código de la interfaz es el mismo que en el ejecutable. Solo se simula el IPC.
BRIDGE = """
window.calls = [];
window.handlers = {};
window.hitRects = [];
window.__TAURI__ = {
  app: {getVersion: async () => "0.1.4"},
  event: {listen: async (name, handler) => { handlers[name] = handler; }},
  core: {invoke: async (cmd, args) => {
    calls.push(cmd);
    if (cmd === "update_hit_rect") hitRects.push(args);
    if (cmd === "get_app_config") {
      if (location.search === "?slow") {
        await new Promise(resolve => { window.finishLoading = resolve; });
      }
      if (location.search === "?fail" && !sessionStorage.retried) {
        sessionStorage.retried = "1";
        throw Error("Error simulado al leer los ajustes");
      }
      return window.testConfig;
    }
    if (cmd === "extract_icon") {
      if (args.path === "uno.exe") throw Error("Icono ilegible");
      return new Promise(() => {});
    }
    if (["list_system_tray_items", "list_power_plans", "get_local_icon_pack_bundle"].includes(cmd)) {
      return new Promise(() => {});
    }
    if (cmd === "get_running_windows") {
      return [{title:"Proyecto", exeName:"Windsurf.exe", exePath:"Windsurf.exe", hwnd:22, pid:31}];
    }
    if (cmd === "list_dev_ports") return [];
    return null;
  }}
};
"""


def check_visibility_preferences(page):
    current = "smart"
    for mode, text in [
        ("immediate", "un solo clic"),
        ("classic", "Los clics no ocultan"),
        ("smart", "1 segundo"),
    ]:
        page.evaluate("document.querySelector('#btn-settings').click()")
        page.click("#tab-behavior")
        assert page.locator('input[name="outsideClickMode"]:checked').input_value() == current
        page.locator(f'.outside-click-modes label:has(input[value="{mode}"])').click()
        assert text in page.inner_text("#outside-click-help")
        page.locator("#set-autohide").set_checked(mode == "classic")
        assert page.locator("#set-autohide-delay").is_enabled() == (mode == "classic")
        page.click("#settings-form button[type=submit]")
        page.wait_for_selector("#settings-modal.open", state="detached")
        page.reload()
        page.wait_for_selector("#pinned-items .dock-item")
        settings = page.evaluate("JSON.parse(localStorage.getItem('growthdock_preview_config_v1')).settings")
        assert settings["outsideClickMode"] == mode
        assert settings["autoHide"] == (mode == "classic")
        current = mode
    print("OK: tres modos de ocultación guardados con temporizador independiente")


def main():
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 1920, "height": 1080})
        page.set_default_timeout(4500)
        page.route("**/*", files)
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#pinned-items .dock-item")
        check_visibility_preferences(page)
        cfg = page.evaluate("JSON.parse(localStorage.getItem('growthdock_preview_config_v1'))")
        cfg["items"] = [
            {"id": name, "name": name, "target": name + ".exe", "kind": "app"}
            for name in ("uno", "dos")
        ]
        cfg["settings"]["weatherLocation"] = ""
        page.add_init_script("window.testConfig = " + json.dumps(cfg) + ";\n" + BRIDGE)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        # Tauri abre la ventana del dock con focus=false. Un clic en Reintentar
        # le daba foco y ocultaba el fallo de la primera creación de los iconos.
        page.add_init_script("if (location.search === '?background') document.hasFocus = () => false;")
        page.goto(ORIGIN + "/index.html?background")
        page.wait_for_selector("#running-items .dock-item")
        assert page.locator("#pinned-items .dock-item").count() == 2
        assert page.locator("#startup-help").is_hidden()
        assert page.evaluate("""!document.hasFocus() && !calls.includes('report_ui_error') &&
            calls.filter(cmd => cmd === 'dock_ready').length === 1""")
        print("OK: primer arranque sin foco y actualización de ventanas sin reintentar")

        # Un evento repetido al volver al borde debe corregir la zona de clics
        # sin reanudar el sondeo dos veces ni enviar el estado nativo del modal.
        page.wait_for_function("hitRects.length > 0")
        page.evaluate("""() => {
            handlers['dock-reveal-changed']({payload:{revealed:false, quick:false}});
            document.getElementById('dock-shell').getBoundingClientRect();
        }""")
        page.wait_for_timeout(380)
        page.evaluate("""() => {
            hitRects.length = 0;
            handlers['dock-reveal-changed']({payload:{revealed:true, quick:false}});
            handlers['dock-reveal-changed']({payload:{revealed:true, quick:false}});
        }""")
        page.wait_for_function("hitRects.length > 0")
        page.wait_for_timeout(380)
        assert page.evaluate("""() => {
            const r = document.getElementById('dock-shell').getBoundingClientRect();
            const first = hitRects[0];
            return first.menuOpen === false && !('modalOpen' in first) &&
                Math.abs(first.surfaceRect.y * innerHeight - r.top) < 2 &&
                Math.abs(first.surfaceRect.x * innerWidth - r.left) < 2 &&
                Math.abs(first.surfaceRect.height * innerHeight - r.height) < 2 &&
                Math.abs(first.surfaceRect.width * innerWidth - r.width) < 2 &&
                Math.abs(first.rect.y * innerHeight - Math.max(0, r.top - 56)) < 2 &&
                Math.abs(first.rect.x * innerWidth - Math.max(0, r.left - 24)) < 2;
        }"""), page.evaluate("hitRects[0]")
        print("OK: zona de clics estable durante la entrada y al repetir el evento del borde")

        assert page.evaluate("""() => {
            handlers['dock-reveal-changed']({payload:{revealed:false, quick:true}});
            const style = getComputedStyle(document.querySelector('#dock-shell'));
            return style.transitionDuration === '0s' && style.pointerEvents === 'none' && style.opacity === '0';
        }""")
        assert page.evaluate("""() => {
            const shell = document.querySelector('#dock-shell');
            const hidden = getComputedStyle(shell).opacity === '0';
            handlers['dock-reveal-changed']({payload:{revealed:true, quick:false}});
            return hidden && !document.body.hasAttribute('data-quick-hide') &&
                getComputedStyle(shell).transitionDuration.startsWith('0.32s');
        }""")
        print("OK: salida rápida y regreso con la animación habitual")

        page.goto(ORIGIN + "/index.html?slow")
        page.wait_for_selector("#startup-help", timeout=6000)
        assert "sigue iniciándose" in page.locator("#startup-help").inner_text()
        page.evaluate("finishLoading()")
        page.wait_for_selector("#running-items .dock-item")
        assert page.locator("#startup-help").is_hidden()
        assert page.evaluate("calls.filter(cmd => cmd === 'get_app_config').length === 1")
        print("OK: una carga lenta termina sola sin mostrar un error")

        page.goto(ORIGIN + "/index.html?fail")
        page.wait_for_selector("#startup-help")
        assert "no pudo terminar" in page.locator("#startup-help").inner_text()
        assert not page.evaluate("calls.includes('dock_ready')")
        page.click("#startup-exit")
        assert page.evaluate("calls.includes('quit_app')")
        page.click("#startup-retry")
        page.wait_for_selector("#running-items .dock-item")
        assert page.locator("#pinned-items .dock-item").count() == 2
        assert page.evaluate("calls.includes('dock_ready')")
        page.locator("#pinned-items .dock-item-btn").first.click(force=True)
        assert page.evaluate("calls.includes('launch_dock_item')")
        page.locator("#btn-quit-app").evaluate("button => button.click()")
        assert page.evaluate("calls.filter(cmd => cmd === 'quit_app').length === 1")
        assert page.locator("#startup-help").is_hidden()
        print("OK: reintento, iconos, ventanas, apertura y salida sin esperar a la bandeja")

        # Si se pierde el módulo de orden, el resto de la interfaz sigue activo.
        page.route("**/icon-order.js", lambda route: route.abort())
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#pinned-items .dock-item")
        assert page.evaluate("calls.includes('dock_ready')")
        assert not errors, errors
        page.route("**/dock.js", lambda route: route.abort())
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#startup-help")
        assert not page.evaluate("calls.includes('dock_ready')")
        page.click("#startup-exit")
        assert page.evaluate("calls.includes('quit_app')")
        print("OK: fallo de módulos, barra nativa disponible y salida independiente")
        browser.close()


if __name__ == "__main__":
    main()
