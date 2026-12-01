(() => {
  window.eval = new Proxy(window.eval, { apply: () => undefined });
})();
