function trustedReplaceFetchResponse(pattern, replacement, propsToMatch) {
  editFetchResponse(requestMatcher(propsToMatch), textReplacer(pattern, replacement));
}
