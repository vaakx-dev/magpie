function trapChain(chain, define) {
  const trapPending = (owner, key, rest) => {
    const prior = Object.getOwnPropertyDescriptor(owner, key);
    let value = owner[key];
    const read = prior?.get ? () => prior.get.call(owner) : () => value;
    const write = prior?.set ? (next) => prior.set.call(owner, next) : (next) => (value = next);
    Object.defineProperty(owner, key, {
      configurable: true,
      get: read,
      set(next) {
        write(next);
        const current = read();
        if (reachable(current)) walk(current, rest);
      },
    });
  };
  const walk = (owner, [key, ...rest]) => {
    if (rest.length === 0) return define(owner, key);
    const current = owner[key];
    if (reachable(current)) return walk(current, rest);
    trapPending(owner, key, rest);
  };
  walk(window, chain.split("."));
}
