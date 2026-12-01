(() => {
  const noop = () => {};
  const api = new Proxy({}, { get: () => noop });
  window.L = api;
  window.J = api;
})();
