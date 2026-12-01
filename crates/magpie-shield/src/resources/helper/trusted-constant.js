function trustedConstant(raw = "undefined") {
  if (raw.startsWith("json:")) return JSON.parse(raw.slice("json:".length));
  if (/^-?\d+(\.\d+)?$/.test(raw)) return Number(raw);
  try {
    return safeConstant(raw);
  } catch {
    return raw;
  }
}
