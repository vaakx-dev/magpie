(() => {
  const noop = () => {};
  const amznads = {
    appendScriptTag: noop,
    appendTargetingToAdServerUrl: noop,
    appendTargetingToQueryString: noop,
    clearTargetingFromGPTAsync: noop,
    doAllTasks: noop,
    doGetAdsAsync: noop,
    doTask: noop,
    detectIframeAndGetURL: noop,
    getAds: noop,
    getAdsAsync: noop,
    getAdForSlot: noop,
    getAdsCallback(_, callback) {
      if (typeof callback === "function") setTimeout(callback, 1);
    },
    getDisplayAds: noop,
    getDisplayAdsAsync: noop,
    getDisplayAdsCallback: noop,
    getKeys: () => [],
    getReferrerURL: () => "",
    getScriptSource: () => "",
    getTargeting: () => ({}),
    getTokens: () => [],
    getValidMilliseconds: () => 0,
    getVideoAds: noop,
    getVideoAdsAsync: noop,
    getVideoAdsCallback: noop,
    handleCallBack: noop,
    hasAds: () => false,
    renderAd: noop,
    saveAds: noop,
    setTargeting: noop,
    setTargetingForGPTAsync: noop,
    setTargetingForGPTSync: noop,
    tryGetAdsAsync: noop,
    updateAds: noop,
  };
  window.amznads = amznads;
  window.amzn_ads = noop;
  window.aax_write = noop;
  window.aax_render_ad = noop;
})();
