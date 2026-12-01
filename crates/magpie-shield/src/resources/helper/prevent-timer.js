function preventTimer(timer, needle, delay = "") {
  const matchesCallback = negatableMatcher(needle);
  const anyDelay = delay === "" || delay === "*";
  const negated = delay.startsWith("!");
  const expectedMs = Number(negated ? delay.slice(1) : delay);
  const matchesDelay = (ms) => anyDelay || (Number(ms) === expectedMs) !== negated;
  proxyApply(timer, ({ args: [callback, ms, ...rest], call }) => {
    if (!matchesCallback(String(callback)) || !matchesDelay(ms)) return call();
    return call([() => {}, ms, ...rest]);
  });
}
