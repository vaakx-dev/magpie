(() => {
  const noop = () => {};
  class EventTargetStub {
    constructor() { this.listeners = new Map(); }
    addEventListener(type, fn) {
      if (!this.listeners.has(type)) this.listeners.set(type, new Set());
      this.listeners.get(type).add(fn);
    }
    removeEventListener(type, fn) {
      const set = this.listeners.get(type);
      if (set) set.delete(fn);
    }
    dispatch(type, detail) {
      const set = this.listeners.get(type);
      if (!set) return;
      for (const fn of set) {
        try { fn(detail); } catch {}
      }
    }
  }
  const AdErrorEvent = { Type: { AD_ERROR: "adError" } };
  const AdEvent = {
    Type: {
      AD_BREAK_READY: "adBreakReady",
      ALL_ADS_COMPLETED: "allAdsCompleted",
      COMPLETE: "complete",
      CONTENT_PAUSE_REQUESTED: "contentPauseRequested",
      CONTENT_RESUME_REQUESTED: "contentResumeRequested",
      LOADED: "loaded",
      STARTED: "start",
    },
  };
  const AdsManagerLoadedEvent = { Type: { ADS_MANAGER_LOADED: "adsManagerLoaded" } };
  class AdsLoader extends EventTargetStub {
    contentComplete() {}
    destroy() {}
    getSettings() { return settings; }
    requestAds() {
      setTimeout(() => {
        this.dispatch(AdErrorEvent.Type.AD_ERROR, {
          getError: () => ({ getErrorCode: () => 1009, getMessage: () => "", getType: () => "adLoadError" }),
        });
      }, 1);
    }
  }
  const settings = {
    setAutoPlayAdBreaks: noop,
    setCookiesEnabled: noop,
    setDisableCustomPlaybackForIOS10Plus: noop,
    setLocale: noop,
    setNumRedirects: noop,
    setPlayerType: noop,
    setPlayerVersion: noop,
    setVpaidMode: noop,
  };
  window.google = window.google || {};
  window.google.ima = {
    AdDisplayContainer: class { initialize() {} destroy() {} },
    AdErrorEvent,
    AdEvent,
    AdsLoader,
    AdsManagerLoadedEvent,
    AdsRenderingSettings: class {},
    AdsRequest: class {},
    ImaSdkSettings: { VpaidMode: { DISABLED: 0, ENABLED: 1, INSECURE: 2 } },
    OmidAccessMode: { FULL: "full", DOMAIN: "domain", LIMITED: "limited" },
    UiElements: { AD_ATTRIBUTION: "adAttribution", COUNTDOWN: "countdown" },
    ViewMode: { FULLSCREEN: "fullscreen", NORMAL: "normal" },
    settings,
  };
})();
