(() => {
  const bridge = window.chrome && window.chrome.webview;
  if (window !== window.top || !bridge) return;
  const seen = { classes: new Set(), ids: new Set() };
  let fresh = { classes: [], ids: [] };
  let queued = false;
  let proceduralQueued = false;
  let generichide = false;
  let proceduralRules = [];
  let pageKnown = false;

  const toMatcher = (pattern) => {
    const match = typeof pattern === "string" && pattern.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(pattern);
  };

  const matchCss = (element, arg, pseudo) => {
    const colon = arg.indexOf(":");
    if (colon === -1) return false;
    const prop = arg.slice(0, colon).trim();
    const expected = arg.slice(colon + 1).trim();
    const actual = getComputedStyle(element, pseudo || null).getPropertyValue(prop).trim();
    return toMatcher(expected)(actual);
  };

  const matchAttr = (element, arg) => {
    const eq = arg.indexOf("=");
    if (eq === -1) return element.hasAttribute(arg.trim());
    const name = arg.slice(0, eq).trim();
    const raw = arg.slice(eq + 1).trim().replace(/^["']|["']$/g, "");
    if (!element.hasAttribute(name)) return false;
    return toMatcher(raw)(element.getAttribute(name) || "");
  };

  const evalOperator = (nodes, operator) => {
    const { type, arg } = operator;
    switch (type) {
      case "css-selector": {
        const next = [];
        for (const node of nodes) {
          try {
            if (node === document) {
              next.push(...document.querySelectorAll(arg));
            } else if (node instanceof Element) {
              next.push(...node.querySelectorAll(arg));
            }
          } catch {}
        }
        return next;
      }
      case "has-text": {
        const match = toMatcher(arg);
        return nodes.filter((node) => node instanceof Element && match(node.textContent || ""));
      }
      case "min-text-length": {
        const min = parseInt(arg, 10) || 0;
        return nodes.filter((node) => node instanceof Element && (node.textContent || "").trim().length >= min);
      }
      case "matches-path": {
        const path = location.pathname + location.search;
        return toMatcher(arg)(path) ? nodes : [];
      }
      case "matches-attr":
        return nodes.filter((node) => node instanceof Element && matchAttr(node, arg));
      case "matches-css":
        return nodes.filter((node) => node instanceof Element && matchCss(node, arg, null));
      case "matches-css-before":
        return nodes.filter((node) => node instanceof Element && matchCss(node, arg, "::before"));
      case "matches-css-after":
        return nodes.filter((node) => node instanceof Element && matchCss(node, arg, "::after"));
      case "upward": {
        const steps = Number(arg);
        const result = new Set();
        for (const node of nodes) {
          if (!(node instanceof Element)) continue;
          if (Number.isInteger(steps) && steps > 0) {
            let cursor = node;
            for (let i = 0; i < steps && cursor; i += 1) cursor = cursor.parentElement;
            if (cursor) result.add(cursor);
          } else {
            try {
              const ancestor = node.closest(arg);
              if (ancestor) result.add(ancestor);
            } catch {}
          }
        }
        return [...result];
      }
      case "xpath": {
        const result = [];
        for (const node of nodes) {
          try {
            const snapshot = document.evaluate(arg, node, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);
            for (let i = 0; i < snapshot.snapshotLength; i += 1) {
              const item = snapshot.snapshotItem(i);
              if (item instanceof Element) result.push(item);
            }
          } catch {}
        }
        return result;
      }
      default:
        return [];
    }
  };

  const applyAction = (element, action) => {
    if (!action) {
      element.style.setProperty("display", "none", "important");
      return;
    }
    switch (action.type) {
      case "remove":
        element.remove();
        return;
      case "style":
        for (const decl of String(action.arg || "").split(";")) {
          const colon = decl.indexOf(":");
          if (colon === -1) continue;
          const prop = decl.slice(0, colon).trim();
          const rawValue = decl.slice(colon + 1).trim();
          const important = /!important$/i.test(rawValue);
          const value = rawValue.replace(/!important$/i, "").trim();
          if (prop && value) element.style.setProperty(prop, value, important ? "important" : "");
        }
        return;
      case "remove-attr":
        element.removeAttribute(action.arg);
        return;
      case "remove-class":
        element.classList.remove(action.arg);
        return;
    }
  };

  const runProcedural = () => {
    proceduralQueued = false;
    if (proceduralRules.length === 0) return;
    for (const rule of proceduralRules) {
      let nodes = [document];
      for (const operator of rule.selector || []) {
        nodes = evalOperator(nodes, operator);
        if (nodes.length === 0) break;
      }
      for (const node of nodes) {
        if (node instanceof Element) applyAction(node, rule.action);
      }
    }
  };

  const queueProcedural = () => {
    if (proceduralQueued || proceduralRules.length === 0) return;
    proceduralQueued = true;
    setTimeout(runProcedural, 80);
  };

  const appendCss = (css) => {
    if (!css) return;
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  };

  const learnPage = (page) => {
    pageKnown = true;
    generichide = Boolean(page.generichide);
    appendCss(page.css);
    if (Array.isArray(page.procedural) && page.procedural.length > 0) {
      proceduralRules = page.procedural;
      runProcedural();
    }
  };

  const learn = (names, list, name) => {
    if (name && !names.has(name)) {
      names.add(name);
      list.push(name);
    }
  };
  const note = (element) => {
    if (generichide) return;
    learn(seen.ids, fresh.ids, element.id);
    element.classList.forEach((name) => learn(seen.classes, fresh.classes, name));
  };
  const send = () => {
    queued = false;
    if (generichide || (fresh.classes.length === 0 && fresh.ids.length === 0)) return;
    bridge.postMessage({ kind: "names", classes: fresh.classes, ids: fresh.ids });
    fresh = { classes: [], ids: [] };
  };
  const queue = () => {
    if (queued || generichide) return;
    queued = true;
    setTimeout(send, 50);
  };
  const scan = (node) => {
    if (generichide || !(node instanceof Element)) return;
    note(node);
    node.querySelectorAll("[id],[class]").forEach(note);
    queue();
  };

  bridge.addEventListener("message", (event) => {
    const message = event.data;
    if (!message || typeof message !== "object") return;
    if (message.kind === "cosmetic:css") {
      appendCss(message.css);
      return;
    }
    if (message.kind === "cosmetic:page") learnPage(message);
  });

  Object.defineProperty(window, Symbol.for("magpie.cosmeticPage"), { value: learnPage });

  new MutationObserver((records) => {
    records.forEach((record) => {
      if (record.type === "attributes") {
        note(record.target);
        queue();
      } else {
        record.addedNodes.forEach(scan);
      }
    });
    queueProcedural();
  }).observe(document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class", "id"],
  });

  if (document.documentElement) scan(document.documentElement);
  document.addEventListener("DOMContentLoaded", () => {
    if (document.documentElement) scan(document.documentElement);
    runProcedural();
  });
  setTimeout(() => {
    if (!pageKnown) bridge.postMessage({ kind: "page" });
  });
})();
