function trustedJsonEditXhrResponse(query, ...extra) {
  editXhrResponse(requestMatcher(scriptletOptions(extra).propsToMatch), jsonTextEditor(trustedJsonEditor(query)));
}
