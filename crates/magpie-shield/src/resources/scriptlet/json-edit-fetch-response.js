function jsonEditFetchResponse(query, ...extra) {
  editFetchResponse(requestMatcher(scriptletOptions(extra).propsToMatch), jsonTextEditor(jsonEditor(query)));
}
