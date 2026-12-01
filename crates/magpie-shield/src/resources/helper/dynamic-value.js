function dynamicValue(raw = "") {
  const now = new Date();
  const TOKENS = {
    $now$: () => String(now.getTime()),
    $currentDate$: () => now.toUTCString(),
    $currentISODate$: () => now.toISOString(),
  };
  return Object.hasOwn(TOKENS, raw) ? TOKENS[raw]() : raw;
}
