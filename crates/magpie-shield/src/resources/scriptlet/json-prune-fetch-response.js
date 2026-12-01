function jsonPruneFetchResponse(rawPaths, rawNeedles, ...extra) {
  const { propsToMatch } = scriptletOptions(extra);
  editFetchResponse(requestMatcher(propsToMatch), jsonTextEditor(jsonPruner(rawPaths, rawNeedles)));
}
