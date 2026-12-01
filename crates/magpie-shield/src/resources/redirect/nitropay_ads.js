(() => {
  if (window.nitroAds) return;
  window.nitroAds = { createAd: () => {}, queue: [] };
})();
