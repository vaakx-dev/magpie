function trustedJsonEditFetchRequest(query, ...extra) {
  editFetchRequest(scriptletOptions(extra).propsToMatch, trustedJsonEditor(query));
}
