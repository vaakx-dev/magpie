(() => {
  const noop = () => {};
  const extern = new Proxy({}, { get: () => noop });
  window.OBR = window.OBR || {};
  window.OBR.extern = extern;
  window.outbrain = { extern };
})();
