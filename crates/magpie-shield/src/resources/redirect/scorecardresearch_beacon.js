(() => {
  const noop = () => {};
  window.COMSCORE = { beacon: noop, purge: () => { window._comscore = []; } };
})();
