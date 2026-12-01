function noWindowOpenIf(pattern) {
  const matches = negatableMatcher(pattern);
  proxyApply("open", ({ args: [url], call }) => (matches(String(url ?? "")) ? null : call()));
}
