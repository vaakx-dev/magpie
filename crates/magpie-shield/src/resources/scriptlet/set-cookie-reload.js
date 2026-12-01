function setCookieReload(name, value, path) {
  if (setCookie(name, value, path)) location.reload();
}
