function jsonPruneXhrResponse(rawPaths, rawNeedles, ...extra) {
  const { propsToMatch } = scriptletOptions(extra);
  editXhrResponse(requestMatcher(propsToMatch), jsonTextEditor(jsonPruner(rawPaths, rawNeedles)));
}
