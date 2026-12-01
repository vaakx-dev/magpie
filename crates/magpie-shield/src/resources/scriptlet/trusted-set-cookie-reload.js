function trustedSetCookieReload(name, value, offsetExpiresSec, path, domain) {
  if (trustedSetCookie(name, value, offsetExpiresSec, path, domain)) location.reload();
}
