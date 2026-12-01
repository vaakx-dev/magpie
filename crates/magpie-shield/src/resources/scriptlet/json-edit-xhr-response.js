function jsonEditXhrResponse(query, ...extra) {
  editXhrResponse(requestMatcher(scriptletOptions(extra).propsToMatch), jsonTextEditor(jsonEditor(query)));
}
