import { invokeCmd, listenEvent } from "./bridge.js";

// Los botones que el controlador traduce a una tecla llegan al WebView como un atajo.
// Solo se aceptan combinaciones que también puede guardar el editor de atajos.
export function mappedShortcut(event) {
  if (event.repeat || event.isComposing || ["Control", "Shift", "Alt", "Meta"].includes(event.key)) {
    return null;
  }
  const functionKey = [event.key, event.code].find((k) => /^(?:F[1-9]|F1[013-9]|F2[0-4])$/.test(k));
  const key = functionKey
    ? functionKey
    : event.code === "Space" ? "Space" : /^(?:Key[A-Z]|Digit[0-9])$/.test(event.code) ? event.code.slice(-1) : "";
  if (!key || (!/^F\d+$/.test(key) && !event.ctrlKey && !event.altKey && !event.metaKey)) return "";
  return [
    event.ctrlKey && "Ctrl", event.altKey && "Alt", event.shiftKey && "Shift", event.metaKey && "Win", key,
  ].filter(Boolean).join("+");
}

export function mouseInput(button) {
  return ({ 1: "middle", 3: "back", 4: "forward", 5: "button6", 6: "button7", 7: "button8" })[button];
}

let stop = () => {};
export function cancelMouseCapture() { stop(); }

export function setupMouseCapture({ mouse, key, modifiers, updatePreview }) {
  const detect = document.getElementById("detect-mouse");
  const hint = document.getElementById("mouse-detection-status");
  let serial = 0;
  let active = 0;
  let timer;

  function finish(message = "") {
    const id = active;
    active = 0;
    clearTimeout(timer);
    detect.textContent = "Detectar botón";
    detect.setAttribute("aria-pressed", "false");
    hint.textContent = message;
    hint.hidden = !message;
    window.removeEventListener("mousedown", onMouse, true);
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("blur", stop);
    if (id) invokeCmd("set_mouse_capture", { id, enabled: false }).catch(() => {});
  }
  stop = () => finish();

  function assignMouse(button) {
    if (!active || !button || ![...mouse.options].some((o) => o.value === button && button !== "off")) return;
    mouse.value = button;
    updatePreview();
    finish("Detectado · " + mouse.selectedOptions[0].textContent + ". Guarda los cambios para asignarlo.");
  }

  function onMouse(event) {
    const button = mouseInput(event.button);
    if (!button) return;
    event.preventDefault();
    event.stopPropagation();
    assignMouse(button);
  }

  function onKey(event) {
    if (event.key === "Tab") return finish();
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopImmediatePropagation();
      return finish("Detección cancelada.");
    }
    const chord = mappedShortcut(event);
    if (chord === null) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (!chord) {
      hint.textContent = "Esa tecla no puede usarse sola. Prueba otro botón o asígnale F13 en el software del ratón.";
      return;
    }
    const parts = chord.split("+");
    key.value = parts.pop();
    for (const mod of modifiers) mod.checked = parts.includes(mod.value);
    updatePreview();
    finish("El botón envía " + chord + ". Al guardar se asignará como atajo de teclado.");
  }

  listenEvent("mouse-button-detected", ([id, button]) => {
    if (active && id === active) assignMouse(button);
  }).catch(() => {});
  detect.addEventListener("click", async () => {
    if (active) return finish("Detección cancelada.");
    const id = ++serial;
    active = id;
    hint.hidden = false;
    hint.textContent = "Pulsa el botón del ratón que quieras usar. Tienes 12 s. Esc cancela.";
    detect.textContent = "Cancelar detección";
    detect.setAttribute("aria-pressed", "true");
    window.addEventListener("mousedown", onMouse, true);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("blur", stop);
    timer = setTimeout(() => finish("Sin señal. Si el botón solo cambia los DPI, asígnale F13 en el software del ratón y vuelve a detectarlo."), 12000);
    try {
      await invokeCmd("set_mouse_capture", { id, enabled: true });
      if (active !== id) await invokeCmd("set_mouse_capture", { id, enabled: false });
    } catch {
      if (active === id) finish("No se pudo iniciar la detección. Puedes elegir un botón de la lista.");
    }
  });
  for (const input of [key, mouse, ...modifiers]) input.addEventListener("change", stop);
}
