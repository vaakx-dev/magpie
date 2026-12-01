function setAttr(selector, attribute, value = "") {
  const MAX_NUMBER = 0x7fff;
  const SAFE_VALUES = new Set(["", "false", "true"]);
  const copied = /^\[([^\]]+)\]$/.exec(value)?.[1];
  const number = /^-?\d+$/.test(value) && Math.abs(Number(value)) <= MAX_NUMBER;
  if (!copied && !number && !SAFE_VALUES.has(value)) return;
  setAttributes(selector, attribute, (element) => (copied ? element.getAttribute(copied) ?? "" : value));
}
