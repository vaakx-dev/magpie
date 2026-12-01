(() => {
  const adsbygoogle = window.adsbygoogle;
  if (adsbygoogle && adsbygoogle.loaded) return;
  const queue = Array.isArray(adsbygoogle) ? adsbygoogle : [];
  const shim = { loaded: true, push() { return 0; } };
  Object.defineProperty(window, "adsbygoogle", { value: shim, configurable: true, writable: true });
  queue.length = 0;
})();
