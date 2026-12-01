(() => {
  const noop = () => {};
  const previous = window.apstag;
  const queue = previous && Array.isArray(previous._Q) ? previous._Q : [];
  const apstag = {
    init: noop,
    fetchBids(config, callback) {
      if (typeof callback === "function") setTimeout(() => callback([]), 1);
    },
    setDisplayBids: noop,
    targetingKeys: () => [],
    renderImp: noop,
    _Q: [],
  };
  window.apstag = apstag;
  for (const item of queue) {
    if (Array.isArray(item) && item[0] === "f" && typeof item[1]?.[1] === "function") {
      setTimeout(() => item[1][1]([]), 1);
    }
  }
})();
