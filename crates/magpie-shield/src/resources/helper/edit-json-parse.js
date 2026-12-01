function editJsonParse(edit, textPattern) {
  const matches = matcher(textPattern);
  proxyApply("JSON.parse", ({ args: [text], call }) => (matches(text) ? edit(call()) : call()));
}
