function jsonlEditXhrResponse(query, ...extra) {
  editXhrResponse(requestMatcher(scriptletOptions(extra).propsToMatch), jsonLinesEditor(jsonEditor(query)));
}
