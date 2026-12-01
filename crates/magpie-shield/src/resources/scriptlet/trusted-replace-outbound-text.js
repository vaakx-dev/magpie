function trustedReplaceOutboundText(chain, pattern, replacement, ...extra) {
  const { condition } = scriptletOptions(extra);
  const matchesCondition = matcher(condition);
  const replace = textReplacer(pattern, replacement);
  proxyApply(chain, ({ call }) => {
    const text = call();
    return typeof text === "string" && matchesCondition(text) ? replace(text) : text;
  });
}
