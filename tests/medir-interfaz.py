"""Ensayo opcional del panel de terminales con datos de ejemplo, sin abrir GrowthDock."""
from math import ceil
from pathlib import Path
from statistics import median
from urllib.parse import unquote, urlsplit

from playwright.sync_api import sync_playwright

ROOT = (Path(__file__).resolve().parents[1] / "ui").resolve()
ORIGIN = "http://127.0.0.1"
RUNS = 30


def files(route):
    url = urlsplit(route.request.url)
    path = (ROOT / unquote(url.path.lstrip("/"))).resolve()
    if url.netloc == "127.0.0.1" and ROOT in path.parents and path.is_file():
        return route.fulfill(path=path)
    route.abort()


# El cronómetro termina al tener la lista en el DOM con dimensiones calculadas.
# Se excluyen la pintura final y los tiempos de la automatización de Playwright.
MEASURE = """async () => {
    if (window.__TAURI__) throw Error("Usa una vista previa aislada");
    const list = document.getElementById("dev-ports-list");
    const panel = document.getElementById("dev-ports-modal");
    if (panel.classList.contains("open")) throw Error("El panel ya estaba abierto");
    const rows = () => list.querySelectorAll(".port-row");
    return new Promise((resolve, reject) => {
        const timeout = setTimeout(() => {
            observer.disconnect();
            reject(Error("El panel no mostró las filas de ejemplo"));
        }, 5000);
        const observer = new MutationObserver(() => {
            if (!panel.classList.contains("open") || rows().length !== 5 ||
                !rows()[4].getBoundingClientRect().height) return;
            const elapsed = performance.now() - start;
            observer.disconnect();
            clearTimeout(timeout);
            resolve(elapsed);
        });
        observer.observe(list, {childList: true});
        observer.observe(panel, {
            attributes: true, attributeFilter: ["class"]
        });
        const start = performance.now();
        document.getElementById("dev-ports-docklet").click();
    });
}"""


def main():
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 1280, "height": 820}, locale="es-PE")
        page.route("**/*", files)
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#dev-ports-docklet[title*=servidores]", state="attached")
        page.wait_for_selector("body:not([data-modal-transition])")
        times = []
        for i in range(5 + RUNS):
            latency = page.evaluate(MEASURE)
            if i >= 5:
                times.append(latency)
            page.locator("#close-dev-ports-modal").evaluate("b => b.click()")
            page.wait_for_selector("body:not([data-modal-transition])")
        print("Chromium", browser.version, "n =", RUNS)
        print("Mediana (ms)", round(median(times), 1))
        print("P95 (ms)", round(sorted(times)[ceil(.95 * RUNS) - 1], 1))
        browser.close()


if __name__ == "__main__":
    main()
