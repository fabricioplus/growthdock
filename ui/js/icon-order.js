// Los accesos fijados se guardan en la configuración. Las ventanas abiertas
// conservan su propio orden durante la sesión sin convertirlas en accesos.
export function moved(items, from, to) {
  if (from === to || from < 0 || to < 0 || from >= items.length || to >= items.length) return items;
  const result = [...items];
  result.splice(to, 0, ...result.splice(from, 1));
  return result;
}

export function orderRunning(entries, keys) {
  if (!keys.length) return entries;
  const positions = new Map(keys.map((key, i) => [key, i]));
  const rank = entry => positions.get(entry.key) ?? keys.length;
  return entries.sort((a, b) => rank(a) - rank(b));
}

export function arrowStep(key, vertical) {
  if (key === (vertical ? "ArrowUp" : "ArrowLeft")) return -1;
  if (key === (vertical ? "ArrowDown" : "ArrowRight")) return 1;
  return 0;
}

export function setupIconOrder({state, els, invokeCmd, syncHitRect, closeSessionsPopover, showToast}) {
  let gesture = null;
  let saving = false;
  let suppressClick = false;
  let runningOrder = [];
  const locked = () => Boolean(state.config?.settings.iconsLocked);
  const vertical = () => ["left", "right"].includes(state.config.settings.position);
  const busy = () => Boolean(gesture || saving);
  const keyOf = el => el.dataset.itemId ?? el.dataset.magKey;
  const buttons = ".dock-items .dock-item-btn";
  const status = document.getElementById("icon-order-status");

  function ordered(entries) {
    if (locked() && !runningOrder.length) runningOrder = [...els.runningItems.children].map(keyOf);
    orderRunning(entries, runningOrder);
    entries.length = Math.min(entries.length, state.config.settings.windowGrouping === "separate" ? 12 : 10);
    if (locked() || runningOrder.length) runningOrder = entries.map(entry => entry.key);
  }

  function focusItem(node) {
    const button = node?.querySelector(".dock-item-btn");
    if (!button || locked()) return;
    closeSessionsPopover();
    button.focus({preventScroll: true});
    button.classList.add("ordering");
    syncHitRect();
  }

  async function move(node, to, keyboard = false) {
    if (!node?.isConnected || locked() || busy()) return;
    const group = node.parentElement;
    const siblings = [...group.children];
    const from = siblings.indexOf(node);
    const next = moved(siblings, from, to);
    if (next === siblings) return;
    saving = true;
    closeSessionsPopover();
    try {
      if (group === els.pinnedItems) {
        const items = state.config.items;
        if (items.length !== siblings.length || items.some((item, i) => item.id !== keyOf(siblings[i]))) {
          throw new Error("La lista de accesos cambió. Vuelve a intentarlo.");
        }
        const result = await invokeCmd("save_dock_items", {items: moved(items, from, to)});
        state.config.items = result.items;
      } else {
        runningOrder = next.map(keyOf);
      }
      // Mantener el mismo botón y sus eventos, también al repetir una tecla.
      group.insertBefore(node, next[to + 1] ?? null);
      if (keyboard && document.hasFocus()) focusItem(node);
      const label = node.querySelector("button")?.getAttribute("aria-label") || "Separador";
      status.textContent = label + ", posición " + (to + 1) + " de " + siblings.length;
    } catch (err) {
      showToast(String(err));
    } finally {
      saving = false;
      syncHitRect();
    }
  }

  function actions(node) {
    const list = [];
    if (!locked() && node?.parentElement.children.length > 1) {
      const group = node.parentElement;
      const i = [...group.children].indexOf(node);
      if (node.matches(".dock-item")) {
        list.push({label: "Mover con flechas", onClick: () => focusItem(node)});
      }
      if (i > 0) list.push({label: "Mover antes", onClick: () => move(node, i - 1)});
      if (i < group.children.length - 1) list.push({label: "Mover después", onClick: () => move(node, i + 1)});
    }
    list.push({
      label: locked() ? "Desbloquear iconos" : "Bloquear posición de los iconos",
      async onClick() {
        if (busy()) return;
        const settings = {...state.config.settings, iconsLocked: !locked()};
        try {
          const result = await invokeCmd("save_settings", {settings});
          state.config.settings = result.settings;
          if (locked()) runningOrder = [...els.runningItems.children].map(keyOf);
          showToast(locked() ? "Posición de los iconos bloqueada" : "Iconos desbloqueados");
        } catch (err) {
          showToast(String(err));
        }
      },
    });
    return list;
  }

  function finish(commit = false) {
    const drag = gesture;
    if (!drag) return;
    gesture = null;
    if (drag.button.hasPointerCapture(drag.id)) drag.button.releasePointerCapture(drag.id);
    if (!drag.ghost) return;
    drag.ghost.remove();
    drag.node.classList.remove("moving");
    delete document.body.dataset.ordering;
    if (drag.target) delete drag.target.dataset.insert;
    if (commit && drag.target) {
      const to = [...drag.node.parentElement.children].indexOf(drag.target);
      move(drag.node, to);
    }
    syncHitRect();
  }

  function track(ev) {
    const drag = gesture;
    if (!drag || ev.pointerId !== drag.id) return;
    if (!(ev.buttons & 1) || locked()) return finish();
    if (!drag.ghost) {
      if (Math.hypot(ev.clientX - drag.x, ev.clientY - drag.y) < 6) return;
      suppressClick = true;
      closeSessionsPopover();
      state.pointer.active = false;
      drag.button.setPointerCapture(drag.id);
      drag.ghost = drag.node.querySelector(".dock-item-visual").cloneNode(true);
      const size = drag.node.offsetWidth;
      drag.ghost.classList.add("icon-ghost");
      drag.ghost.setAttribute("aria-hidden", "true");
      drag.ghost.style.width = drag.ghost.style.height = size + "px";
      drag.node.classList.add("moving");
      document.body.dataset.ordering = "true";
      document.body.append(drag.ghost);
      syncHitRect();
    }
    drag.ghost.style.left = ev.clientX + "px";
    drag.ghost.style.top = ev.clientY + "px";
    const group = drag.node.parentElement;
    const rect = group.getBoundingClientRect();
    const isVertical = vertical();
    const coordinate = isVertical ? ev.clientY : ev.clientX;
    let target = null;
    if (ev.clientX >= rect.left - 18 && ev.clientX <= rect.right + 18 &&
        ev.clientY >= rect.top - 18 && ev.clientY <= rect.bottom + 18) {
      let nearest = Infinity;
      for (const item of group.children) {
        const box = item.getBoundingClientRect();
        const center = isVertical ? box.top + box.height / 2 : box.left + box.width / 2;
        const distance = Math.abs(coordinate - center);
        if (distance < nearest) {
          nearest = distance;
          target = item;
        }
      }
    }
    if (target === drag.node) target = null;
    if (drag.target === target) return;
    if (drag.target) delete drag.target.dataset.insert;
    drag.target = target;
    if (drag.target) {
      const nodes = [...group.children];
      drag.target.dataset.insert = nodes.indexOf(target) < nodes.indexOf(drag.node) ? "before" : "after";
    }
  }

  const shell = els.dockShell;
  shell.addEventListener("dragstart", ev => {
    if (ev.target.closest(".dock-items")) ev.preventDefault();
  });
  document.addEventListener("pointerdown", ev => {
    suppressClick = false;
    if (ev.button !== 0 || !ev.isPrimary || busy() || locked() || state.modalOpen || state.contextMenuOpen) return;
    const button = ev.target.closest(buttons);
    if (!button) return;
    button.classList.remove("ordering");
    gesture = {button, node: button.closest(".dock-item"), id: ev.pointerId, x: ev.clientX, y: ev.clientY};
  });
  document.addEventListener("pointermove", track);
  document.addEventListener("pointerup", ev => {
    if (gesture?.id === ev.pointerId) finish(true);
  });
  for (const type of ["pointercancel", "lostpointercapture"]) {
    document.addEventListener(type, ev => {
      if (gesture?.id === ev.pointerId) finish();
    });
  }
  document.addEventListener("click", ev => {
    if (!suppressClick || ev.detail === 0) return;
    suppressClick = false;
    ev.preventDefault();
    ev.stopImmediatePropagation();
  }, true);
  window.addEventListener("blur", () => { finish(); syncHitRect(); });
  shell.addEventListener("focusin", syncHitRect);
  shell.addEventListener("focusout", ev => {
    ev.target.classList.remove("ordering");
    syncHitRect();
  });
  document.addEventListener("keydown", ev => {
    if (ev.key === "Escape" && gesture) return finish();
    if (locked() || state.modalOpen || state.contextMenuOpen || !ev.target.matches(buttons)) return;
    if (ev.key === "Escape") return ev.target.blur();
    if (ev.altKey || ev.ctrlKey || ev.metaKey || ev.shiftKey) return;
    const step = arrowStep(ev.key, vertical());
    if (!step) return;
    ev.preventDefault();
    const node = ev.target.closest(".dock-item");
    move(node, [...node.parentElement.children].indexOf(node) + step, true);
  });

  return {
    ordered, busy, actions, cancel: () => finish(),
    dragging: () => Boolean(gesture?.ghost),
    keyboard: () => !locked() && document.hasFocus() &&
      document.activeElement?.matches(".dock-item-btn:is(:focus-visible, .ordering)"),
  };
}
