function safeStorageValue(raw = "") {
  const MAX_NUMBER = 0x7fff;
  const TOKENS = {
    undefined: "undefined",
    false: "false",
    true: "true",
    null: "null",
    "": "",
    emptyStr: "",
    emptyObj: "{}",
    emptyArr: "[]",
    yes: "yes",
    no: "no",
    on: "on",
    off: "off",
    accept: "accept",
    accepted: "accepted",
    reject: "reject",
    rejected: "rejected",
    allowed: "allowed",
    denied: "denied",
    $remove$: "$remove$",
  };
  if (Object.hasOwn(TOKENS, raw)) return TOKENS[raw];
  if (/^\d+$/.test(raw) && Number(raw) <= MAX_NUMBER) return raw;
  throw new TypeError(`unsafe storage value: ${raw}`);
}
