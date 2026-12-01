function preventClipboardWrite(pattern) {
  const matches = matcher(pattern);
  proxyApply("Clipboard.prototype.writeText", ({ args: [text], call }) => (matches(String(text)) ? Promise.resolve() : call()));
}
