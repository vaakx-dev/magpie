function preventFetch(propsToMatch, body) {
  const matches = requestMatcher(propsToMatch);
  proxyApply("fetch", ({ args, call }) => {
    const details = fetchDetails(...args);
    if (!matches(details)) return call();
    const response = new Response(body, { status: 200, statusText: "OK" });
    return Promise.resolve(Object.defineProperty(response, "url", { value: details.url }));
  });
}
