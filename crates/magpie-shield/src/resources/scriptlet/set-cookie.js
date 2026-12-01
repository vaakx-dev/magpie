function setCookie(name, value, path = "/") {
  const MAX_NUMBER = 0x7fff;
  const SAFE_VALUES = new Set([
    "", "accept", "accepted", "agree", "agreed", "allow", "allowed", "approve", "approved", "checked",
    "denied", "deny", "disable", "disabled", "dismiss", "dismissed", "enable", "enabled", "essential",
    "false", "hide", "hidden", "n", "necessary", "no", "off", "ok", "on", "reject", "rejected", "true",
    "y", "yes",
  ]);
  const safe = SAFE_VALUES.has(value.toLowerCase()) || (/^-?\d+$/.test(value) && Math.abs(Number(value)) <= MAX_NUMBER);
  if (!safe) return false;
  return writeCookie(name, value, path === "none" ? [] : [`path=${path}`]);
}
