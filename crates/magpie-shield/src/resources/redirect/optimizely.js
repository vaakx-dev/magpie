(() => {
  const noop = () => {};
  const state = {
    getActiveExperimentIds: () => [],
    getCampaignStates: () => ({}),
    getDecisionObject: () => null,
    getDecisionString: () => null,
    getExperimentStates: () => ({}),
    getPageStates: () => ({}),
    getRedirectInfo: () => null,
    getVariationMap: () => ({}),
    isGlobalHoldback: () => false,
  };
  const optimizely = window.optimizely;
  const queue = Array.isArray(optimizely) ? optimizely : [];
  window.optimizely = {
    initialized: true,
    get: (name) => (name === "state" ? state : {}),
    push: noop,
  };
  queue.length = 0;
})();
