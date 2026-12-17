import { invokeCmd } from "./bridge.js";

export function portGroups(entries, includeAll, query = "") {
  const groups = new Map();
  const q = query.toLowerCase().trim();
  for (const item of entries) {
    const key = item.groupPid || item.pid;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(item);
  }
  // Incluir siempre el grupo entero. Un filtro nunca debe ocultar qué se cerrará.
  return [...groups.values()].filter(rows =>
    (includeAll || rows.some(e => e.isDev)) && rows.some(e =>
      [e.processName, e.commandHint, e.parentName, e.serviceName, e.pid, e.port, e.url]
        .join(" ").toLowerCase().includes(q)
    )
  );
}

function node(tag, css, text = "") {
  const n = document.createElement(tag);
  n.className = css;
  n.textContent = text;
  return n;
}

function button(text, action, title = text) {
  const b = node("button", "btn btn-xs", text);
  b.type = "button";
  b.title = title;
  b.setAttribute("aria-label", title);
  b.addEventListener("click", action);
  return b;
}

function confirmStop(rows, name) {
  const dialog = document.getElementById("stop-confirm");
  const pids = new Set(rows.map(r => r.pid));
  document.getElementById("stop-title").textContent = "Detener " + name;
  document.getElementById("stop-details").textContent =
    "PID " + [...pids].join(", ") + " · " + rows.map(r => ":" + r.port).join(", ");
  dialog.returnValue = "cancel";
  return new Promise(resolve => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "stop"), {once: true});
    dialog.showModal();
  });
}

export function renderPorts(els, state, refresh, toast) {
  const groups = portGroups(state.devPorts, state.devPortsIncludeAll, state.devPortsQuery);
  const count = groups.reduce((sum, rows) => sum + rows.length, 0);
  els.devPortsModalBadge.textContent = count + (count === 1 ? " puerto" : " puertos");
  els.tabPortsDev.classList.toggle("active", !state.devPortsIncludeAll);
  els.tabPortsAll.classList.toggle("active", state.devPortsIncludeAll);
  els.tabPortsDev.setAttribute("aria-selected", String(!state.devPortsIncludeAll));
  els.tabPortsAll.setAttribute("aria-selected", String(state.devPortsIncludeAll));
  const out = document.createDocumentFragment();
  const status = document.getElementById("ports-message");
  if (!groups.length) out.append(node("p", "dev-ports-empty", state.devPortsQuery
    ? "Sin coincidencias. Prueba con otro puerto o proyecto." : "No hay puertos activos en esta vista."));
  for (const rows of groups) {
    const main = rows.find(e => e.serviceName) || rows.find(e => e.commandHint) || rows[0];
    const name = main.serviceName || main.commandHint || main.processName;
    const group = node("section", "port-group");
    const head = node("header", "port-head");
    const title = node("div", "port-project");
    const origin = main.serviceName ? "Servicio de Windows" : main.parentName || main.processName;
    const processes = new Set(rows.map(r => r.pid)).size;
    title.append(node("h3", "", name), node("span", "", origin + " · " + processes +
      (processes === 1 ? " proceso" : " procesos")));
    head.append(title);
    if (rows.every(e => e.canStop && e.startedAt)) {
      const stop = button(rows.length > 1 ? "Detener grupo" : "Detener", async () => {
        if (!await confirmStop(rows, name)) return;
        stop.disabled = true;
        try {
          const endpoints = rows.map(({pid, port, startedAt}) => ({pid, port, startedAt}));
          const n = await invokeCmd("stop_port_group", {endpoints});
          status.textContent = n === 1 ? "Proceso detenido." : n + " procesos detenidos.";
        } catch (error) {
          status.textContent = String(error);
        } finally {
          await new Promise(resolve => setTimeout(resolve, 180));
          await refresh(state.devPortsIncludeAll);
          stop.disabled = false;
        }
      });
      stop.classList.add("stop-group");
      head.append(stop);
    } else {
      head.append(node("span", "port-protected", "Solo lectura"));
    }
    group.append(head);
    for (const e of rows) {
      const row = node("div", "port-row");
      const label = node("div", "port-meta");
      label.append(node("strong", "", (e.commandHint && e.commandHint !== name ? e.commandHint + " · " : "") + e.processName),
        node("span", "", "PID " + e.pid + " · " + e.protocol + " · " + e.localAddr));
      const open = button("Abrir", async () => {
        try { await invokeCmd("launch_dock_item", {target: e.url, args: null}); }
        catch (err) { toast(String(err)); }
      }, "Abrir " + e.url);
      const copy = button("Copiar", async () => {
        try { await navigator.clipboard.writeText(e.url); toast("Dirección copiada"); }
        catch { toast(e.url); }
      }, "Copiar " + e.url);
      row.append(node("span", "port-number", ":" + e.port), label, copy, open);
      group.append(row);
    }
    out.append(group);
  }
  els.devPortsList.replaceChildren(out);
}
