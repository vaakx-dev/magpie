function removeNodeText(nodeName, needle) {
  const matches = matcher(needle);
  editNodeText(nodeName, (text) => (matches(text) ? "" : text));
}
