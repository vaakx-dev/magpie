function trapChain(chain, define) {
  const walk = (owner, [key, ...rest]) => {
    if (rest.length === 0) return define(owner, key);
    const current = owner[key];
    if (reachable(current)) return walk(current, rest);
    let value = current;
    Object.defineProperty(owner, key, {
      configurable: true,
      get: () => value,
      set(next) {
        value = next;
        if (reachable(next)) walk(next, rest);
      },
    });
  };
  walk(window, chain.split("."));
}
