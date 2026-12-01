function removeCookie(needle) {
  const EXPIRED = "Thu, 01 Jan 1970 00:00:00 GMT";
  const matches = matcher(needle);
  const host = location.hostname;
  const names = document.cookie
    .split(";")
    .map((entry) => entry.split("=")[0].trim())
    .filter((name) => name && matches(name));
  names.forEach((name) => {
    [`path=/`, `path=/; domain=${host}`, `path=/; domain=.${host}`].forEach((scope) => {
      document.cookie = `${name}=; expires=${EXPIRED}; ${scope}`;
    });
  });
}
