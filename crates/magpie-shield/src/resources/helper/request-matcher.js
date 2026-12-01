function requestMatcher(propsToMatch = "") {
  const PROPERTY = /^(url|method|body|mode|credentials|headers|responseType):(.*)$/s;
  const tests = propsToMatch
    .split(/\s+/)
    .filter(Boolean)
    .map((token) => {
      const [, key, value] = PROPERTY.exec(token) ?? [, "url", token];
      const matches = matcher(value);
      return (details) => matches(details[key] ?? "");
    });
  return (details) => tests.every((test) => test(details));
}
