function writeCookie(name, value, attributes = []) {
  const pair = `${encodeURIComponent(name)}=${encodeURIComponent(value)}`;
  if (document.cookie.split(/;\s*/).includes(pair)) return false;
  document.cookie = [pair, ...attributes].join("; ");
  return true;
}
