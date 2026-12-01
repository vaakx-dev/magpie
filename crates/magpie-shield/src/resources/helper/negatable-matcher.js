function negatableMatcher(pattern) {
  if (!pattern?.startsWith("!")) return matcher(pattern);
  const matches = matcher(pattern.slice(1));
  return (text) => !matches(text);
}
