(() => {
  const NO_CHOSEN_VARIATION = -1;
  const noop = () => {};
  window.cxApi = {
    chooseVariation: () => 0,
    getChosenVariation: () => NO_CHOSEN_VARIATION,
    setAllowHash: noop,
    setChosenVariation: noop,
    setCookiePath: noop,
    setDomainName: noop,
    NO_CHOSEN_VARIATION,
    NOT_PARTICIPATING: -2,
    ORIGINAL_VARIATION: 0,
  };
})();
