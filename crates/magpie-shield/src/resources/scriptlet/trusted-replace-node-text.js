function trustedReplaceNodeText(nodeName, pattern, replacement, ...extra) {
  const replace = textReplacer(pattern, replacement);
  let remaining = Number(scriptletOptions(extra).sedCount) || Infinity;
  editNodeText(
    nodeName,
    (text) => {
      if (remaining <= 0) return text;
      const next = replace(text);
      if (next !== text) remaining -= 1;
      return next;
    },
    extra,
  );
}
