"""Ensayo opcional con Playwright y ventanas simuladas, sin iniciar el dock de Windows."""
from pathlib import Path
from urllib.parse import unquote, urlsplit

from playwright.sync_api import sync_playwright

ROOT = (Path(__file__).resolve().parents[1] / "ui").resolve()
ORIGIN = "http://127.0.0.1"


def files(route):
    url = urlsplit(route.request.url)
    path = (ROOT / unquote(url.path.lstrip("/"))).resolve()
    if url.netloc != "127.0.0.1" or ROOT not in path.parents or not path.is_file():
        return route.abort()
    if path.name == "bridge.js":
        source = path.read_text(encoding="utf-8").replace(
            "return mockRunningWindows;",
            """return [
              {hwnd: 61, pid: 71, title: "Notas", exeName: "notepad.exe", exePath: "notepad.exe"},
              ...Array.from({length: Number(location.search.slice(1)) || 1}, (_, i) => ({
                hwnd: 100+i, pid: 80, title: "Proyecto " + (i+1), exeName: "Windsurf.exe", exePath: "Windsurf.exe"
              }))
            ];""",
        )
        return route.fulfill(body=source, content_type="text/javascript")
    return route.fulfill(path=path)


def open_preview(page, count=8):
    page.goto(f"{ORIGIN}/index.html?{count}")
    page.wait_for_selector('#dev-ports-docklet[title*=servidores]', state="attached")
    assert not page.evaluate("Boolean(window.__TAURI__)")


def check_sessions(page, count):
    open_preview(page, count)
    page.locator('button[aria-label="Windsurf"]').hover(force=True)
    page.wait_for_selector(".sessions-popover.open")
    page.wait_for_timeout(350)  # Terminar la magnificación.
    header = page.locator(".sessions-header")
    assert header.locator(".sessions-app-name").inner_text() == "Windsurf"
    assert header.locator(".sessions-count-pill").inner_text() == str(count)
    assert header.get_by_text("+ Nueva").is_visible()
    assert page.locator(".session-row").count() == count
    page.locator(".sessions-list").evaluate("el => el.scrollTop = el.scrollHeight")
    assert page.evaluate("""() => {
        const box = selector => document.querySelector(selector).getBoundingClientRect();
        const strip = box('.dock-stage'), card = box('.sessions-popover');
        const head = box('.sessions-header'), last = box('.session-row:last-child');
        const button = box('.sessions-header .btn');
        return card.left >= strip.left && card.right <= strip.right &&
          card.top >= strip.top && card.bottom <= strip.bottom &&
          head.top >= card.top && button.top >= head.top && button.bottom <= head.bottom &&
          last.bottom <= card.bottom && last.top >= head.bottom;
    }""")


def center(node):
    box = node.bounding_box()
    return box["x"] + box["width"] / 2, box["y"] + box["height"] / 2


def drag(page, source, target, cancel=False):
    page.mouse.move(*center(source))
    page.wait_for_timeout(250)
    page.mouse.down()
    page.mouse.move(*center(target), steps=12)
    if cancel:
        page.keyboard.press("Escape")
    page.mouse.up()


def check_order(page, vertical):
    pinned = page.locator("#pinned-items .dock-item")
    running = page.locator("#running-items .dock-item")
    def keys(group):
        return group.evaluate_all("els => els.map(el => el.dataset.magKey)")
    before = keys(pinned)
    page.evaluate("""() => {
        window.activations = 0;
        document.querySelector('#dock-shell').addEventListener('click', e => {
            if (e.target.closest('.dock-item-btn')) window.activations++;
        }, true);
    }""")
    drag(page, pinned.first, pinned.nth(1), cancel=True)
    assert keys(pinned) == before
    drag(page, pinned.first, pinned.nth(1))
    assert keys(pinned)[:2] == before[:2][::-1]
    assert page.evaluate("window.activations") == 0
    pinned.nth(1).click(button="right", force=True)
    page.get_by_text("Mover con flechas", exact=True).click()
    page.keyboard.press("ArrowUp" if vertical else "ArrowLeft")
    assert keys(pinned) == before
    page.keyboard.press("Escape")
    apps = keys(running)
    drag(page, running.first, running.nth(1))
    assert keys(running) == apps[::-1]
    pinned.first.click(button="right", force=True)
    page.get_by_text("Bloquear posición de los iconos", exact=True).first.click()
    open_preview(page)
    drag(page, pinned.first, pinned.nth(1))
    pinned.first.locator("button").focus()
    page.keyboard.press("ArrowDown" if vertical else "ArrowRight")
    assert keys(pinned) == before
    pinned.first.click(button="right", force=True)
    page.get_by_text("Desbloquear iconos", exact=True).click()
    pinned.first.locator("button").focus()
    page.keyboard.press("ArrowDown" if vertical else "ArrowRight")
    open_preview(page)
    assert keys(pinned)[:2] == before[:2][::-1]


def main():
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        for edge, scale in [("bottom", 1), ("top", 1.25), ("left", 1.5), ("right", 1)]:
            page = browser.new_page(viewport={"width": 2752, "height": 1440}, device_scale_factor=scale)
            page.set_default_timeout(4500)
            page.route("**/*", files)
            errors = []
            page.on("pageerror", lambda error: errors.append(str(error)))
            open_preview(page)
            page.evaluate("""edge => {
                const key = "growthdock_preview_config_v1";
                const cfg = JSON.parse(localStorage.getItem(key));
                Object.assign(cfg.settings, {position: edge, iconSize: 52, edgeOffsetPx: 48, magnification: 1.5});
                localStorage.setItem(key, JSON.stringify(cfg));
            }""", edge)
            for count in (1, 3, 4, 5, 8, 20):
                check_sessions(page, count)
            check_order(page, edge in ("left", "right"))
            assert not errors, errors
            print(edge, scale, "OK")
            page.close()
        browser.close()


if __name__ == "__main__":
    main()
