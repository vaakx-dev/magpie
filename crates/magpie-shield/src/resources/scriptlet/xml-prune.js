function xmlPrune(selector, check, urlPattern) {
  editResponses(requestMatcher(urlPattern), xmlPruner(selector, check));
}
