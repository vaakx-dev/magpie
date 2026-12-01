function matcher(pattern) {
  if (pattern === undefined || pattern === "") return () => true;
  const literal = /^\/(.+)\/([dimsuy]*)$/.exec(pattern);
  if (!literal) return (text) => String(text).includes(pattern);
  const expression = new RegExp(literal[1], literal[2]);
  return (text) => expression.test(String(text));
}
