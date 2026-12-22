import { cancelMouseCapture, setupMouseCapture } from "./mouse-capture.js";

const tabs = [...document.querySelectorAll("#settings-form [role=tab]")];
const errorBox = document.getElementById("settings-error");
const key = document.getElementById("set-hotkey-key");
const mouse = document.getElementById("set-dock-mouse");
const modifiers = [...document.querySelectorAll(".shortcut-modifiers input")];
const preview = document.getElementById("shortcut-preview");
const clickModes = document.getElementById("settings-form").elements.namedItem("outsideClickMode");
const autoHide = document.getElementById("set-autohide");
const clickHelp = {
  classic: "Los clics no ocultan el dock. Puedes activar el temporizador al alejar el cursor.",
  smart: "Se oculta con dos clics en un máximo de 1 segundo. Vuelve al borde para mostrarlo.",
  immediate: "Se oculta con un solo clic. Vuelve al borde para mostrarlo.",
};

function updateVisibilityHelp() {
  document.getElementById("outside-click-help").textContent = clickHelp[clickModes.value];
  document.getElementById("set-autohide-delay").disabled = !autoHide.checked;
}

function showPanel(tab) {
  cancelMouseCapture();
  for (const item of tabs) {
    const selected = item === tab;
    item.setAttribute("aria-selected", String(selected));
    item.tabIndex = selected ? 0 : -1;
    document.getElementById(item.getAttribute("aria-controls")).hidden = !selected;
  }
  document.querySelector(".settings-content").scrollTop = 0;
}

export function shortcutSettings() {
  const parts = modifiers.filter((v) => v.checked).map((v) => v.value);
  const dockShortcut = key.value ? [...parts, key.value].join("+") : "";
  return { dockShortcut, dockMouseButton: mouse.value };
}

function updatePreview() {
  const { dockShortcut, dockMouseButton } = shortcutSettings();
  const mouseLabel = dockMouseButton === "off" ? "" : mouse.selectedOptions[0].textContent;
  preview.textContent = [dockShortcut.replaceAll("+", " + "), mouseLabel].filter(Boolean).join("  /  ") || "Sin atajos";
  errorBox.hidden = true;
}

export function showSettingsError(message) {
  errorBox.textContent = String(message);
  errorBox.hidden = false;
  if (/atajo|combinación|tecla|modificador/i.test(message)) {
    document.getElementById("tab-shortcuts").click();
    key.focus();
  }
}

export function openPreferences(settings) {
  clickModes.value = settings.outsideClickMode || "smart";
  updateVisibilityHelp();
  const tokens = (settings.dockShortcut || "").split("+");
  key.value = tokens.pop();
  for (const mod of modifiers) mod.checked = tokens.includes(mod.value);
  mouse.value = settings.dockMouseButton || "off";
  updatePreview();
  showPanel(tabs[0]);
}

export function setupPreferences(loadDiagnostics) {
  for (const el of [autoHide, ...clickModes]) el.addEventListener("change", updateVisibilityHelp);
  for (const [i, tab] of tabs.entries()) {
    tab.addEventListener("click", () => {
      showPanel(tab);
      if (tab.id === "tab-diagnostics") loadDiagnostics();
    });
    tab.addEventListener("keydown", (event) => {
      const next = { ArrowDown: i + 1, ArrowRight: i + 1, ArrowUp: i - 1, ArrowLeft: i - 1,
        Home: 0, End: tabs.length - 1 }[event.key];
      if (next === undefined) return;
      event.preventDefault();
      const target = tabs[(next + tabs.length) % tabs.length];
      target.click();
      target.focus();
    });
  }
  for (const [name, keys] of [
    ["Funciones", Array.from({ length: 24 }, (_, i) => "F" + (i + 1)).filter((k) => k !== "F12")],
    ["Letras y números", [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789", "Space"]],
  ]) {
    const group = document.createElement("optgroup");
    group.label = name;
    for (const value of keys) group.append(new Option(value === "Space" ? "Espacio" : value, value));
    key.append(group);
  }
  setupMouseCapture({ mouse, key, modifiers, updatePreview });
  document.getElementById("clear-hotkey").addEventListener("click", () => {
    cancelMouseCapture();
    key.value = "";
    for (const mod of modifiers) mod.checked = false;
    updatePreview();
  });
  for (const el of [key, mouse, ...modifiers]) el.addEventListener("change", updatePreview);
}
