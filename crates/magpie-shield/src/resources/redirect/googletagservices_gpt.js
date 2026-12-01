(() => {
  const noop = () => {};
  const chain = () => slot;
  const slot = {
    addService: chain,
    clearCategoryExclusions: chain,
    clearTargeting: chain,
    defineSizeMapping: chain,
    get: () => null,
    getAdUnitPath: () => "",
    getAttributeKeys: () => [],
    getCategoryExclusions: () => [],
    getDomId: () => "",
    getSlotElementId: () => "",
    getSlotId: () => ({ getDomId: () => "" }),
    getTargeting: () => [],
    getTargetingKeys: () => [],
    set: chain,
    setCategoryExclusion: chain,
    setClickUrl: chain,
    setCollapseEmptyDiv: chain,
    setTargeting: chain,
    updateTargetingFromMap: chain,
  };
  const pubads = {
    addEventListener: () => pubads,
    clear: noop,
    clearCategoryExclusions: () => pubads,
    clearTagForChildDirectedTreatment: () => pubads,
    clearTargeting: () => pubads,
    collapseEmptyDivs: noop,
    defineOutOfPagePassback: () => slot,
    definePassback: () => slot,
    disableInitialLoad: noop,
    display: noop,
    enableAsyncRendering: noop,
    enableLazyLoad: noop,
    enableSingleRequest: noop,
    enableSyncRendering: noop,
    enableVideoAds: noop,
    get: () => null,
    getAttributeKeys: () => [],
    getTargeting: () => [],
    getTargetingKeys: () => [],
    getSlots: () => [],
    refresh: noop,
    removeEventListener: () => true,
    set: () => pubads,
    setCategoryExclusion: () => pubads,
    setCentering: noop,
    setCookieOptions: () => pubads,
    setForceSafeFrame: () => pubads,
    setLocation: () => pubads,
    setPrivacySettings: () => pubads,
    setPublisherProvidedId: () => pubads,
    setRequestNonPersonalizedAds: () => pubads,
    setSafeFrameConfig: () => pubads,
    setTagForChildDirectedTreatment: () => pubads,
    setTargeting: () => pubads,
    setVideoContent: () => pubads,
    updateCorrelator: noop,
  };
  const companionAds = { addEventListener: noop, enableSyncLoading: noop, setRefreshUnfilledSlots: noop };
  const content = { addEventListener: noop, setContent: noop };
  const gpt = window.googletag || {};
  const cmd = Array.isArray(gpt.cmd) ? gpt.cmd : [];
  gpt.apiReady = true;
  gpt.pubadsReady = true;
  gpt.companionAds = () => companionAds;
  gpt.content = () => content;
  gpt.defineOutOfPageSlot = () => slot;
  gpt.defineSlot = () => slot;
  gpt.destroySlots = noop;
  gpt.disablePublisherConsole = noop;
  gpt.display = noop;
  gpt.enableServices = noop;
  gpt.getVersion = () => "";
  gpt.pubads = () => pubads;
  gpt.setAdIframeTitle = noop;
  gpt.sizeMapping = () => ({ addSize() { return this; }, build() { return []; } });
  gpt.cmd = {
    push(fn) {
      if (typeof fn === "function") {
        try { fn(); } catch {}
      }
      return 0;
    },
  };
  window.googletag = gpt;
  for (const fn of cmd) {
    if (typeof fn === "function") {
      try { fn(); } catch {}
    }
  }
})();
