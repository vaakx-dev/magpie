function jsonPruner(rawPaths = "", rawNeedles = "") {
  const WILDCARDS = new Set(["*", "[]"]);
  const ITEM_REMOVER = "[-]";
  const split = (raw) => raw.split(/\s+/).filter(Boolean).map((path) => path.split("."));
  const paths = split(rawPaths);
  const needles = split(rawNeedles);
  const found = (value, parts) =>
    parts.every((part) => {
      if (!reachable(value) || !(part in value)) return false;
      value = value[part];
      return true;
    });
  const removeItems = (items, rest) => {
    if (!Array.isArray(items)) return;
    const kept = items.filter((item) => !reachable(item) || !found(item, rest));
    items.splice(0, items.length, ...kept);
  };
  const remove = (value, [part, ...rest]) => {
    if (!reachable(value)) return;
    if (part === ITEM_REMOVER) return removeItems(value, rest);
    const keys = WILDCARDS.has(part) ? Object.keys(value) : [part].filter((key) => key in value);
    keys.forEach((key) => (rest.length === 0 ? delete value[key] : remove(value[key], rest)));
  };
  return (value) => {
    if (!reachable(value) || !needles.every((needle) => found(value, needle))) return value;
    paths.forEach((path) => remove(value, path));
    return value;
  };
}
