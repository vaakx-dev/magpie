function removeNodeText(nodeName, needle, ...extra) {
  const matches = matcher(needle);
  editNodeText(nodeName, (text) => (matches(text) ? "" : text), extra);
}
