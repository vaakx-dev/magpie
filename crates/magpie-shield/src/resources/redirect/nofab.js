(() => {
  const noop = () => {};
  class BlockAdBlock {
    check() { return false; }
    clearEvent() {}
    emitEvent() { return this; }
    on(detected, fn) {
      if (!detected && typeof fn === "function") setTimeout(fn, 1);
      return this;
    }
    onDetected() { return this; }
    onNotDetected(fn) { return this.on(false, fn); }
    setOption() { return this; }
  }
  const instance = new BlockAdBlock();
  window.fuckAdBlock = instance;
  window.blockAdBlock = instance;
  window.sniffAdBlock = instance;
  window.FuckAdBlock = BlockAdBlock;
  window.BlockAdBlock = BlockAdBlock;
  window.SniffAdBlock = BlockAdBlock;
  window.importFAB = noop;
})();
