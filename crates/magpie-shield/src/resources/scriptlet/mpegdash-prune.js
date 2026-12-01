function mpegdashPrune(selector, urlPattern) {
  editResponses(requestMatcher(urlPattern), xmlPruner(selector));
}
