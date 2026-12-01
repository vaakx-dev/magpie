function trustedJsonEditFetchResponse(query, ...extra) {
  editFetchResponse(requestMatcher(scriptletOptions(extra).propsToMatch), jsonTextEditor(trustedJsonEditor(query)));
}
