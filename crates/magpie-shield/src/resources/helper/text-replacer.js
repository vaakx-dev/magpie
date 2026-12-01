function textReplacer(pattern, replacement = "") {
  const DEFAULT_FLAGS = "gms";
  const literal = /^\/(.+)\/([dgimsuy]*)$/s.exec(pattern);
  const source = literal ? literal[1] : pattern.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const expression = new RegExp(source, literal?.[2] || DEFAULT_FLAGS);
  return (text) => String(text).replace(expression, replacement);
}
