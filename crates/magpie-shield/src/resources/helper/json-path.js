function jsonPath(query) {
  const { parse: parseJson } = nativeJson();
  const KEY = /^(?:\*|\/(?:\\.|[^/])+\/[a-z]*|[^.[\]=!^*$+]+)/;
  const COMPARISON = /^(==|!=|\^=|\*=|\$=)(.*)$/s;
  const ASSIGNMENT = /^(\+?=)(.*)$/s;
  const COMPARE = {
    "==": (value, expected) => value === expected,
    "!=": (value, expected) => value !== expected,
    "^=": (value, expected) => typeof value === "string" && value.startsWith(expected),
    "*=": (value, expected) => typeof value === "string" && value.includes(expected),
    "$=": (value, expected) => typeof value === "string" && value.endsWith(expected),
  };
  const keyTest = (raw) => {
    if (raw === "*") return () => true;
    const literal = /^\/(.+)\/([a-z]*)$/.exec(raw);
    if (!literal) return (key) => key === raw;
    const expression = new RegExp(literal[1], literal[2]);
    return (key) => expression.test(key);
  };
  const closingBracket = (text) => {
    let depth = 0;
    let quote = "";
    for (let index = 0; index < text.length; index += 1) {
      const char = text[index];
      if (quote && char === "\\") index += 1;
      else if (quote) quote = char === quote ? "" : quote;
      else if (char === '"' || char === "'") quote = char;
      else if (char === "[") depth += 1;
      else if (char === "]" && --depth === 0) return index;
    }
    return text.length;
  };
  const keyStep = (kind, text) => {
    const [raw] = KEY.exec(text) ?? [""];
    return { step: { kind, matches: keyTest(raw || "*") }, rest: text.slice(raw.length) };
  };
  const filterStep = (text) => {
    const end = closingBracket(text);
    const negated = text[2] === "!";
    const { steps, rest } = parse(text.slice(negated ? 3 : 2, end));
    const [, operator, expected] = COMPARISON.exec(rest) ?? [];
    const target = operator && parseJson(expected);
    const test = operator ? (value) => COMPARE[operator](value, target) : () => true;
    return { step: { kind: "filter", negated, steps, test }, rest: text.slice(end + 1) };
  };
  const nextStep = (text) => {
    if (text.startsWith("..")) return keyStep("descend", text.slice(2));
    if (text.startsWith(".")) return keyStep("child", text.slice(1));
    if (text.startsWith("[?")) return filterStep(text);
    return null;
  };
  const parse = (source) => {
    const steps = [];
    let text = source.startsWith("$") ? source.slice(1) : source;
    for (let next = nextStep(text); next; next = nextStep(text)) {
      steps.push(next.step);
      text = next.rest;
    }
    return { steps, rest: text };
  };
  const children = ({ value }, matches) =>
    reachable(value)
      ? Object.keys(value)
          .filter(matches)
          .map((key) => ({ owner: value, key, value: value[key] }))
      : [];
  const descendants = (node, matches, seen = new WeakSet()) => {
    if (!reachable(node.value) || seen.has(node.value)) return [];
    seen.add(node.value);
    return children(node, () => true).flatMap((child) => [
      ...(matches(child.key) ? [child] : []),
      ...descendants(child, matches, seen),
    ]);
  };
  const selected = (node, { negated, steps, test }) =>
    select([node], steps).some(({ value }) => test(value)) !== negated;
  const visit = (node, step) => {
    switch (step.kind) {
      case "child":
        return children(node, step.matches);
      case "descend":
        return descendants(node, step.matches);
      default:
        return selected(node, step) ? [node] : [];
    }
  };
  const select = (nodes, steps) => steps.reduce((current, step) => current.flatMap((node) => visit(node, step)), nodes);
  const remove = (nodes) => {
    const [items, properties] = [nodes.filter(({ owner }) => Array.isArray(owner)), nodes.filter(({ owner }) => !Array.isArray(owner))];
    items.sort((first, second) => second.key - first.key).forEach(({ owner, key }) => owner.splice(Number(key), 1));
    properties.forEach(({ owner, key }) => delete owner[key]);
  };
  const { steps, rest } = parse(query.replace(/^v2:/, ""));
  const [, operator, raw] = ASSIGNMENT.exec(rest) ?? [];
  const change = (nodes) => {
    switch (operator) {
      case "=":
        return nodes.forEach(({ owner, key }) => (owner[key] = parseJson(raw)));
      case "+=":
        return nodes.forEach(({ value }) => reachable(value) && Object.assign(value, parseJson(raw)));
      default:
        return remove(nodes);
    }
  };
  const selectFrom = (holder) => select([{ owner: holder, key: "root", value: holder.root }], steps);
  return {
    assigns: operator !== undefined,
    matches: (root) => selectFrom({ root }).length > 0,
    edit(root) {
      const holder = { root };
      change(selectFrom(holder));
      return holder.root;
    },
  };
}
