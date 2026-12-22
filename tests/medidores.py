"""Recorrido sin red de preferencias, lectura manual y conexiones simuladas."""
from iconos import ORIGIN, files, sync_playwright


def main():
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width": 1600, "height": 960})
        page.set_default_timeout(4500)
        page.route("**/*", files)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.on("dialog", lambda dialog: dialog.accept())
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#pinned-items .dock-item")
        page.evaluate("document.querySelector('#btn-settings').click()")
        page.click("#tab-ai")
        choices = page.locator("#ai-choices input")
        assert choices.count() == 5
        assert page.locator("#ai-choices svg").count() == 5
        for choice in choices.all():
            if not choice.is_checked():
                choice.evaluate("el => el.click()")
        page.click("#settings-form button[type=submit]")
        page.wait_for_function("document.querySelectorAll('.ai-compact-row').length === 5")
        assert page.evaluate("""() => {
          const rows = Array.from(document.querySelectorAll('.ai-compact-row'));
          const box = document.querySelector('#ai-docklet').getBoundingClientRect();
          return rows.every(el => {
            const b = el.getBoundingClientRect();
            return b.top >= box.top && b.bottom <= box.bottom && b.left >= box.left && b.right <= box.right;
          });
        }""")
        print("OK five switches and five compact meters")
        page.set_viewport_size({"width": 860, "height": 620})
        page.goto(ORIGIN + "/ai-monitor.html")
        page.wait_for_function("document.querySelectorAll('.ai-card').length === 5")
        page.get_by_text("Mostrar en la terminal", exact=True).click()
        page.get_by_text("Quitar de la terminal", exact=True).click()
        page.get_by_text("Conectar Gemini CLI", exact=True).click()
        page.wait_for_selector(".meter-placeholder strong:text-is('31')")
        page.get_by_text("Registrar cuota", exact=True).click()
        page.fill("#reading-5", "101%")
        page.click("#reading-form button[type=submit]")
        assert page.inner_text("#reading-error")
        page.select_option("#reading-direction", "left")
        page.fill("#reading-5", "72,0%")
        page.fill("#reading-168", "80")
        page.click("#reading-form button[type=submit]")
        page.wait_for_selector("#google-reading", state="hidden")
        chat = page.locator(".ai-card").filter(has_text="Gemini Chat")
        assert chat.locator(".ring-pct").inner_text() == "28%"
        assert "20%" in chat.locator(".secondary-top").inner_text()
        assert "Manual" in chat.inner_text()
        assert page.locator(".ai-card").filter(has_text="Antigravity").locator(".ring-pct").inner_text() == "24%"
        page.reload()
        page.wait_for_selector(".ai-card")
        assert chat.locator(".ring-pct").inner_text() == "28%"
        assert page.evaluate("Array.from(document.querySelectorAll('.ai-card')).every(el => el.scrollWidth <= el.clientWidth+1)")
        print("OK independent quotas, percentage validation, Codex and Gemini CLI")
        page.set_viewport_size({"width": 1600, "height": 960})
        page.goto(ORIGIN + "/index.html")
        page.wait_for_selector("#pinned-items .dock-item")
        page.evaluate("document.querySelector('#btn-settings').click()")
        page.click("#tab-ai")
        assert page.locator("#ai-choices input:checked").count() == 5
        for choice in choices.all():
            choice.evaluate("el => el.click()")
        page.click("#settings-form button[type=submit]")
        page.wait_for_function("document.querySelector('#ai-docklet').hidden")
        page.reload()
        page.wait_for_selector("#pinned-items .dock-item")
        assert page.locator("#ai-docklet").is_hidden()
        assert not errors, errors
        print("OK disabled providers remain hidden after restart")
        browser.close()


if __name__ == "__main__":
    main()
