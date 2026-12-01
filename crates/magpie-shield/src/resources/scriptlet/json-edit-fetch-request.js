function jsonEditFetchRequest(query, ...extra) {
  editFetchRequest(scriptletOptions(extra).propsToMatch, jsonEditor(query));
}
