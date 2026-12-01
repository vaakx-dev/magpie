(() => {
  const abort = (() => {
    const token = `magpie${Math.random().toString(36).slice(2)}`;
    window.addEventListener("error", (event) => {
      if (String(event.message).includes(token)) event.preventDefault();
    }, true);
    return () => { throw new ReferenceError(token); };
  })();
  delete window.PopAds;
  delete window.popns;
  Object.defineProperties(window, { PopAds: { set: abort }, popns: { set: abort } });
})();
