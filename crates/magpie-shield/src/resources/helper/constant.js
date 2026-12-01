function safeConstant(raw = "undefined") {
  const MAX_NUMBER = 0x7fff;
  const TOKENS = {
    undefined: () => undefined,
    false: () => false,
    true: () => true,
    null: () => null,
    "": () => "",
    emptyStr: () => "",
    emptyObj: () => ({}),
    emptyArr: () => [],
    noopFunc: () => () => {},
    trueFunc: () => () => true,
    falseFunc: () => () => false,
    throwFunc: () => () => { throw new Error(); },
    noopPromiseResolve: () => () => Promise.resolve(),
    noopPromiseReject: () => () => Promise.reject(),
    yes: () => "yes",
    no: () => "no",
  };
  if (Object.hasOwn(TOKENS, raw)) return TOKENS[raw]();
  const number = /^-?\d+(\.\d+)?$/.test(raw) ? Number(raw) : NaN;
  if (Math.abs(number) <= MAX_NUMBER) return number;
  throw new TypeError(`unsafe constant: ${raw}`);
}
