function preventCanvas(contextType) {
  const matches = negatableMatcher(contextType);
  proxyApply("HTMLCanvasElement.prototype.getContext", ({ args: [type], call }) => (matches(String(type)) ? null : call()));
}
