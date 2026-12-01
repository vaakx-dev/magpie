function boostTimer(timer, needle, delay = "1000", boost = "0.05") {
  const MIN_BOOST = 0.001;
  const MAX_BOOST = 50;
  const matchesCallback = matcher(needle === "*" ? "" : needle);
  const anyDelay = delay === "*";
  const expectedMs = Number.parseInt(delay, 10) || 1000;
  const factor = Math.min(Math.max(Number.parseFloat(boost) || 0.05, MIN_BOOST), MAX_BOOST);
  proxyApply(timer, ({ args: [callback, ms, ...rest], call }) => {
    const boosted = (anyDelay || Number(ms) === expectedMs) && matchesCallback(String(callback));
    return boosted ? call([callback, ms * factor, ...rest]) : call();
  });
}
