function trustedReplaceXhrResponse(pattern, replacement, propsToMatch) {
  editXhrResponse(requestMatcher(propsToMatch), textReplacer(pattern, replacement));
}
