import { invokeCmd } from "./bridge.js";

// Una fila por proceso, aunque escuche en varios puertos.
export function portGroups(entries, includeAll, query = "") {
  const groups = new Map();
  const q = query.toLowerCase().trim();
  for (const item of entries) {
    if (!groups.has(item.pid)) groups.set(item.pid, []);
    groups.get(item.pid).push(item);
  }
  return [...groups.values()].filter(rows =>
    (includeAll || rows.some(e => e.isDev)) && rows.some(e =>
      [e.processName, e.commandHint, e.parentName, e.serviceName, e.pid, e.port, e.url]
        .join(" ").toLowerCase().includes(q)
    )
  );
}

export function stopTargets(rows, entries, includeRelated = false) {
  const key = rows[0]?.groupPid;
  if (!includeRelated || !key) return rows;
  const group = entries.filter(e => e.groupPid === key);
  if (group.some(e => e.serviceName || !e.canStop || !e.startedAt)) return rows;
  return group;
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

function confirmStop(rows, entries) {
  const dialog = document.getElementById("stop-confirm");
  const related = document.getElementById("stop-related");
  const details = document.getElementById("stop-details");
  const submit = document.getElementById("confirm-stop");
  const first = rows[0];
  const group = stopTargets(rows, entries, true);
  related.parentElement.hidden = group.length <= rows.length;
  related.checked = false;
  const targets = () => related.checked ? group : rows;
  function update() {
    document.getElementById("stop-title").textContent = related.checked
      ? "Detener grupo" : "Detener " + (first.serviceName || first.commandHint || first.processName);
    details.textContent = portGroups(targets(), true).map(list =>
      list[0].processName + " · PID " + list[0].pid + " · " + list.map(e => ":" + e.port).join(", ")
    ).join("\n");
    submit.textContent = related.checked ? "Detener grupo" : "Detener";
  }
  related.onchange = update;
  update();
  dialog.returnValue = "cancel";
  return new Promise(resolve => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "stop" ? targets() : null), {once: true});
    dialog.showModal();
  });
}

function makeRow(rows, entries, query, stopProcess, toast) {
  const e = rows[0];
  const row = node("div", "port-row");
  row.dataset.pid = e.pid;
  const ports = rows.length > 1 ? node("select", "port-number") : node("span", "port-number", ":" + e.port);
  if (rows.length > 1) {
    ports.setAttribute("aria-label", "Puerto de " + e.processName + " · PID " + e.pid);
    for (const entry of rows) ports.append(new Option(":" + entry.port, String(entry.port)));
    const match = rows.find(x => query.trim() && x.url.includes(query.trim()));
    if (match) ports.value = String(match.port);
  }
  const selected = () => rows[ports.selectedIndex] || e;
  const label = node("div", "port-meta");
  const name = e.serviceName || e.commandHint || e.processName;
  const detail = [name !== e.processName && e.processName, e.serviceName ? "Servicio" : e.parentName].filter(Boolean).join(" · ");
  const hint = [name, detail, "PID " + e.pid, ...rows.map(p => p.protocol + " " + p.localAddr + ":" + p.port)].filter(Boolean).join("\n");
  label.title = hint;
  label.append(node("strong", "", name));
  if (detail) label.append(node("span", "", detail));
  const pid = node("span", "port-pid", "PID " + e.pid);
  const open = button("Abrir", async () => {
    try { await invokeCmd("launch_dock_item", {target: selected().url, args: null}); }
    catch (err) { toast(String(err)); }
  });
  const copy = button("Copiar", async () => {
    const url = selected().url;
    try { await navigator.clipboard.writeText(url); toast("Dirección copiada"); }
    catch { toast(url); }
  });
  function links() {
    for (const b of [open,copy]) {
      b.title = b.textContent + " " + selected().url;
      b.setAttribute("aria-label", b.title);
    }
  }
  links();
  ports.onchange = links;
  const stop = button("Detener", () => stopProcess(rows, entries, stop), "Detener " + name + " · PID " + e.pid);
  stop.classList.add("stop-process");
  if (!rows.every(item => item.canStop && item.startedAt)) {
    stop.disabled = true;
    stop.title = "Windows protege el proceso o no permite identificarlo con seguridad.";
    stop.setAttribute("aria-label", stop.title);
  }
  row.append(ports, label, pid, copy, open, stop);
  return row;
}

export function renderPorts(els, state, refresh, toast) {
  const processes = portGroups(state.devPorts, state.devPortsIncludeAll, state.devPortsQuery);
  const count = processes.length;
  els.devPortsModalBadge.textContent = count + (count === 1 ? " proceso" : " procesos");
  els.tabPortsDev.classList.toggle("active", !state.devPortsIncludeAll);
  els.tabPortsAll.classList.toggle("active", state.devPortsIncludeAll);
  els.tabPortsDev.setAttribute("aria-selected", String(!state.devPortsIncludeAll));
  els.tabPortsAll.setAttribute("aria-selected", String(state.devPortsIncludeAll));
  const status = document.getElementById("ports-message");
  async function stopProcess(rows, entries, stop) {
    const confirmed = await confirmStop(rows, entries);
    if (!confirmed) return;
    stop.disabled = true;
    try {
      const endpoints = confirmed.map(({pid, port, startedAt}) => ({pid, port, startedAt}));
      const n = await invokeCmd("stop_port_group", {endpoints});
      status.textContent = rows[0].serviceName ? "Solicitud enviada al servicio."
        : n === 1 ? "Proceso detenido." : n + " procesos detenidos.";
    } catch (error) {
      status.textContent = String(error);
    } finally {
      await new Promise(resolve => setTimeout(resolve, 180));
      if (els.devPortsModal.classList.contains("open")) await refresh(state.devPortsIncludeAll);
      stop.disabled = false;
    }
  }
  const out = document.createDocumentFragment();
  if (!count) out.append(node("p", "dev-ports-empty", state.devPortsQuery
    ? "Sin coincidencias. Prueba con otro puerto o proyecto." : "No hay puertos activos en esta vista."));
  for (const rows of processes) out.append(makeRow(rows, state.devPorts, state.devPortsQuery, stopProcess, toast));
  els.devPortsList.replaceChildren(out);
}
