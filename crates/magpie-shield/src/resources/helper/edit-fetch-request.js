function editFetchRequest(propsToMatch, edit) {
  const matches = requestMatcher(propsToMatch);
  const editBody = jsonTextEditor(edit);
  proxyApply("fetch", ({ args: [input, init], call }) => {
    if (typeof init?.body !== "string" || !matches(fetchDetails(input, init))) return call();
    return call([input, { ...init, body: editBody(init.body) }]);
  });
}
