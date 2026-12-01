function trustedReplaceNodeText(nodeName, pattern, replacement, ...extra) {
  const { condition, sedCount } = scriptletOptions(extra);
  const matchesCondition = matcher(condition);
  const replace = textReplacer(pattern, replacement);
  let remaining = Number(sedCount) || Infinity;
  editNodeText(nodeName, (text) => {
    if (remaining <= 0 || !matchesCondition(text)) return text;
    const next = replace(text);
    if (next !== text) remaining -= 1;
    return next;
  });
}
