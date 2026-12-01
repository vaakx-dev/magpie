function noevalIf(needle) {
  const matches = matcher(needle);
  proxyApply("eval", ({ args: [code], call }) => (matches(String(code)) ? undefined : call()));
}
