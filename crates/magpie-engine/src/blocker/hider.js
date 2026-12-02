function hider(postNames) {
  const NAMES_DELAY_MS = 50;
  const PROCEDURAL_DELAY_MS = 80;
  const COLLAPSIBLE = "img, iframe, frame, object, embed, video, audio, input[type='image' i]";
  const blocked = new Set();
  let seen = { classes: new Set(), ids: new Set() };
  let fresh = { classes: [], ids: [] };
  let namesQueued = false;
  let proceduralQueued = false;
  let generichide = false;
  let proceduralRules = [];

  const matcher = (pattern) => {
    const literal = /^\/(.+)\/([dimsuy]*)$/.exec(pattern);
    if (!literal) return (value) => value.includes(pattern);
    const expression = new RegExp(literal[1], literal[2]);
    return (value) => expression.test(value);
  };

  const matchesCss = (element, arg, pseudo) => {
    const colon = arg.indexOf(":");
    if (colon === -1) return false;
    const property = arg.slice(0, colon).trim();
    const expected = arg.slice(colon + 1).trim();
    return matcher(expected)(getComputedStyle(element, pseudo).getPropertyValue(property).trim());
  };

  const matchesAttr = (element, arg) => {
    const equals = arg.indexOf("=");
    if (equals === -1) return element.hasAttribute(arg.trim());
    const name = arg.slice(0, equals).trim();
    const expected = arg.slice(equals + 1).trim().replace(/^["']|["']$/g, "");
    return element.hasAttribute(name) && matcher(expected)(element.getAttribute(name));
  };

  const childPosition = (element) => [...element.parentElement.children].indexOf(element) + 1;

  const relative = (element, selector) => {
    const [prefix, combinator] = /^\s*([>+~]?)\s*/.exec(selector);
    const rest = selector.slice(prefix.length);
    if (combinator === ">" || (combinator === "" && prefix !== "")) {
      return [...element.querySelectorAll(`:scope ${combinator} ${rest}`)];
    }
    if (combinator === "") return element.matches(selector) ? [element] : [];
    if (!element.parentElement) return [];
    const anchor = `:scope > :nth-child(${childPosition(element)})`;
    return [...element.parentElement.querySelectorAll(`${anchor} ${combinator} ${rest}`)];
  };

  const select = (node, selector) => (node === document ? [...document.querySelectorAll(selector)] : relative(node, selector));

  const ancestor = (element, arg) => {
    const steps = Number(arg);
    if (!Number.isInteger(steps)) return element.parentElement?.closest(arg);
    let cursor = element;
    for (let step = 0; step < steps && cursor; step += 1) cursor = cursor.parentElement;
    return cursor;
  };

  const xpath = (node, expression) => {
    const result = document.evaluate(expression, node, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);
    return Array.from({ length: result.snapshotLength }, (_, index) => result.snapshotItem(index));
  };

  const textOf = (element) => element.textContent ?? "";

  const evaluate = (nodes, { type, arg }) => {
    const elements = nodes.filter((node) => node instanceof Element);
    switch (type) {
      case "css-selector":
        return nodes.flatMap((node) => select(node, arg));
      case "has-text":
        return elements.filter((element) => matcher(arg)(textOf(element)));
      case "min-text-length":
        return elements.filter((element) => textOf(element).trim().length >= Number.parseInt(arg, 10));
      case "matches-path":
        return matcher(arg)(location.pathname + location.search) ? nodes : [];
      case "matches-attr":
        return elements.filter((element) => matchesAttr(element, arg));
      case "matches-css":
        return elements.filter((element) => matchesCss(element, arg, null));
      case "matches-css-before":
        return elements.filter((element) => matchesCss(element, arg, "::before"));
      case "matches-css-after":
        return elements.filter((element) => matchesCss(element, arg, "::after"));
      case "upward":
        return [...new Set(elements.map((element) => ancestor(element, arg)).filter(Boolean))];
      case "xpath":
        return nodes.flatMap((node) => xpath(node, arg)).filter((node) => node instanceof Element);
      default:
        return [];
    }
  };

  const restyle = (element, declarations) => {
    declarations.split(";").forEach((declaration) => {
      const colon = declaration.indexOf(":");
      if (colon === -1) return;
      const property = declaration.slice(0, colon).trim();
      const raw = declaration.slice(colon + 1).trim();
      const priority = /!important$/i.test(raw) ? "important" : "";
      element.style.setProperty(property, raw.replace(/!important$/i, "").trim(), priority);
    });
  };

  const act = (element, action) => {
    switch (action?.type) {
      case undefined:
        return element.style.setProperty("display", "none", "important");
      case "remove":
        return element.remove();
      case "style":
        return restyle(element, String(action.arg));
      case "remove-attr":
        return element.removeAttribute(action.arg);
      case "remove-class":
        return element.classList.remove(action.arg);
    }
  };

  const apply = (rule) => {
    try {
      const matched = rule.selector.reduce((nodes, operator) => evaluate(nodes, operator), [document]);
      matched.filter((node) => node instanceof Element).forEach((element) => act(element, rule.action));
    } catch {}
  };

  const runProcedural = () => {
    proceduralQueued = false;
    proceduralRules.forEach(apply);
  };

  const queueProcedural = () => {
    if (proceduralQueued || proceduralRules.length === 0) return;
    proceduralQueued = true;
    setTimeout(runProcedural, PROCEDURAL_DELAY_MS);
  };

  const learnName = (names, list, name) => {
    if (!name || names.has(name)) return;
    names.add(name);
    list.push(name);
  };

  const note = (element) => {
    learnName(seen.ids, fresh.ids, element.id);
    element.classList.forEach((name) => learnName(seen.classes, fresh.classes, name));
  };

  const sendNames = () => {
    namesQueued = false;
    if (generichide || (fresh.classes.length === 0 && fresh.ids.length === 0)) return;
    postNames(fresh);
    fresh = { classes: [], ids: [] };
  };

  const queueNames = () => {
    if (namesQueued || generichide) return;
    namesQueued = true;
    setTimeout(sendNames, NAMES_DELAY_MS);
  };

  const scan = (node) => {
    if (generichide || !(node instanceof Element)) return;
    note(node);
    node.querySelectorAll("[id],[class]").forEach(note);
    queueNames();
  };

  const scanDocument = () => scan(document.documentElement);

  const showsBlocked = (element) => [element.currentSrc, element.src, element.data].some((source) => blocked.has(source));

  const collapseWithin = (node) => {
    if (blocked.size === 0 || !(node instanceof Element)) return;
    [node, ...node.querySelectorAll(COLLAPSIBLE)]
      .filter((element) => element.matches(COLLAPSIBLE) && showsBlocked(element))
      .forEach((element) => element.style.setProperty("display", "none", "important"));
  };

  const added = (node) => {
    collapseWithin(node);
    scan(node);
  };

  const observe = (records) => {
    records.forEach((record) => {
      if (record.type !== "attributes") return record.addedNodes.forEach(added);
      if (generichide) return;
      note(record.target);
      queueNames();
    });
    queueProcedural();
  };

  new MutationObserver(observe).observe(document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class", "id"],
  });
  scanDocument();
  document.addEventListener("DOMContentLoaded", () => {
    scanDocument();
    runProcedural();
  });

  return {
    learn(page) {
      generichide = Boolean(page.generichide);
      proceduralRules = page.procedural ?? [];
      seen = { classes: new Set(), ids: new Set() };
      fresh = { classes: [], ids: [] };
      runProcedural();
      scanDocument();
    },
    collapse(url) {
      blocked.add(url);
      collapseWithin(document.documentElement);
    },
  };
}
