function trustedSetCookie(name, value, offsetExpiresSec = "", path = "/", domain = "") {
  const UNIT_SECS = { "": 1, day: 86400, year: 31536000 };
  const [, amount = "", unit = ""] = /^(\d*)(day|year)?$/.exec(offsetExpiresSec) ?? [];
  const offsetSecs = (unit && !amount ? 1 : Number(amount)) * UNIT_SECS[unit];
  const expires = offsetSecs ? [`expires=${new Date(Date.now() + offsetSecs * 1000).toUTCString()}`] : [];
  const scope = [path === "none" ? "" : `path=${path}`, domain && `domain=${domain}`].filter(Boolean);
  return writeCookie(name, dynamicValue(value), [...scope, ...expires]);
}
