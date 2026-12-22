import { getProviderSvg } from "./icons-svg.js";

export const meters = [
  ["claude-code", "Claude Code", "Cuotas de statusLine", "CLD", "#eb9770"],
  ["codex", "Codex", "ChatGPT · Cuotas de la sesión", "CDX", "#41cbaa"],
  ["gemini-chat", "Gemini Chat", "Cuenta personal · Registro manual", "GEM", "#ad93fb"],
  ["antigravity", "Antigravity", "Cuotas de los modelos Gemini", "AGY", "#75adff"],
  ["gemini", "Gemini CLI", "Solicitudes en 24 h · AfterModel", "CLI", "#69baff"],
];

export function meterName(sub) {
  return meters.find(m => m[0] === sub.provider)?.[1] || sub.name;
}

export function activeMeters(subs) {
  return (subs || []).filter(s => s.enabled !== false);
}

export function meterReading(sub) {
  const type = sub.measurementSource;
  const count = sub.provider === "gemini";
  const valid = w => w && !(w.autoReset === false && Date.parse(w.nextResetAt) <= Date.now());
  const known = type !== "" && (!count || type === "counter" || type === undefined);
  const available = Boolean(known && (valid(sub.primaryWindow) || valid(sub.secondaryWindow)));
  const paused = sub.autoTrackLocal === false;
  const label = paused ? "En pausa" : !known ? "Sin datos" : !available ? "Vencida"
    : ({local: "Local", official: "Oficial", manual: "Manual", saved: "Guardada", counter: "Local"})[type] || "Local";
  return { count, available, paused, label, primaryValid: Boolean(valid(sub.primaryWindow)), secondaryValid: Boolean(valid(sub.secondaryWindow)) };
}

export function loadMeterChoices(subs) {
  const choices = document.getElementById("ai-choices");
  choices.replaceChildren();
  for (const [id, name, detail, , color] of meters) {
    if (id === "claude-code" || id === "gemini-chat") {
      const title = document.createElement("h4");
      title.textContent = id === "claude-code" ? "Asistentes de código" : "Google · Gemini";
      choices.appendChild(title);
    }
    const row = document.createElement("label");
    row.className = "meter-choice";
    row.style.setProperty("--provider", color);
    row.innerHTML = `<span class="meter-icon" aria-hidden="true">${getProviderSvg(id)}</span>
      <span><strong>${name}</strong><small>${detail}</small></span>
      <input class="pill-switch" type="checkbox" value="${id}" aria-label="${name}" />`;
    row.querySelector("input").checked = subs.some(s => s.provider === id && s.enabled !== false);
    choices.appendChild(row);
  }
}

export function selectedMeters() {
  return Array.from(document.querySelectorAll("#ai-choices input:checked"), input => input.value);
}
