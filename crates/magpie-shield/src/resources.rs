use adblock::resources::{MimeType, PermissionMask, Resource, ResourceType};
use base64::{Engine as _, engine::general_purpose::STANDARD};

const TRANSPARENT_GIF_BASE64: &str = "R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";
const TRANSPARENT_PNG_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAADUlEQVQImWP4//8/AwAI/AL+hc2rNAAAAABJRU5ErkJggg==";
const SILENT_MP3_BASE64: &str = "//uQxAAAAAAAAAAAAAAAAAAAAAAAWGluZwAAAA8AAAACAAABhgC7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u7u8AAAA8TEFNRTMuMTAwAc0AAAAAAAAAABSAJAJAQgAAgAAAAYY7h9/kAAAAAAAAAAAAAAAAAAAA//uQxAAD8AAAaQAAAAgAAA0gAAABAAABpAAAACAAADSAAAAE";
const SILENT_MP4_BASE64: &str = "AAAAIGZ0eXBpc29tAAACAGlzb21pc28yYXZjMW1wNDEAAAAIZnJlZQAAAu1tZGF0AAACrgYF//+q3EXpvebZSLeWLNgg2SPu73gyNjQgLSBjb3JlIDE1NSByMjkwMSAxZDBmZmY5IC0gSC4yNjQvTVBFRy00IEFWQyBjb2RlYyAtIENvcHlyaWdodCAyMDAzLTIwMTggLSBodHRwOi8vd3d3LnZpZGVvbGFuLm9yZy94MjY0Lmh0bWwgLSBv";

const NOOP_JS: &str = "(() => {})();";
const NOOP_HTML: &str = "<!DOCTYPE html><html><head></head><body></body></html>";
const NOOP_VAST: &str = "<VAST version=\"3.0\"/>";

const ADSBYGOOGLE_JS: &str = r#"(() => {
  const adsbygoogle = window.adsbygoogle;
  if (adsbygoogle && adsbygoogle.loaded) return;
  const queue = Array.isArray(adsbygoogle) ? adsbygoogle : [];
  const shim = { loaded: true, push() { return 0; } };
  Object.defineProperty(window, "adsbygoogle", { value: shim, configurable: true, writable: true });
  queue.length = 0;
})();"#;

const GPT_JS: &str = r#"(() => {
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
})();"#;

const GTM_JS: &str = r#"(() => {
  const noop = () => {};
  window.ga = window.ga || noop;
  const layer = window.dataLayer;
  if (!Array.isArray(layer)) return;
  const runCallback = (entry) => {
    if (entry && typeof entry.eventCallback === "function") {
      setTimeout(entry.eventCallback, 1);
    }
  };
  if (layer.hide && typeof layer.hide.end === "function") {
    try { layer.hide.end(); } catch {}
  }
  const originalPush = layer.push.bind(layer);
  layer.push = (...items) => {
    items.forEach(runCallback);
    return originalPush(...items);
  };
  layer.forEach(runCallback);
})();"#;

const ANALYTICS_JS: &str = r#"(() => {
  const noop = () => {};
  const tracker = { get: noop, set: noop, send: noop };
  const name = typeof window.GoogleAnalyticsObject === "string" && window.GoogleAnalyticsObject ? window.GoogleAnalyticsObject : "ga";
  const previous = window[name];
  const queue = previous && Array.isArray(previous.q) ? previous.q : [];
  const ga = (...args) => {
    const last = args[args.length - 1];
    if (typeof last === "function") {
      try { last(tracker); } catch {}
    } else if (last && typeof last === "object" && typeof last.hitCallback === "function") {
      setTimeout(last.hitCallback, 1);
    }
  };
  ga.create = () => tracker;
  ga.getByName = () => tracker;
  ga.getAll = () => [tracker];
  ga.remove = noop;
  ga.loaded = true;
  window[name] = ga;
  for (const args of queue) {
    ga(...args);
  }
})();"#;

const IMA_JS: &str = r#"(() => {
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
})();"#;

const APSTAG_JS: &str = r#"(() => {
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
})();"#;

const PREBID_ADS_JS: &str = "window.canRunAds = true; window.isAdBlockActive = false;";

const FUCKADBLOCK_JS: &str = r#"(() => {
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
})();"#;

const FINGERPRINT2_JS: &str = r#"(() => {
  class Fingerprint2 {
    get(callback) {
      if (typeof callback === "function") setTimeout(() => callback("", []), 1);
    }
  }
  Fingerprint2.get = (options, callback) => {
    const fn = typeof options === "function" ? options : callback;
    if (typeof fn === "function") setTimeout(() => fn([]), 1);
  };
  Fingerprint2.getPromise = () => Promise.resolve([]);
  Fingerprint2.x64hash128 = () => "00000000000000000000000000000000";
  window.Fingerprint2 = Fingerprint2;
})();"#;

const SCRIPTLET_SET_CONSTANT: &str = r#"function setConstant(chain, rawValue) {
  if (!chain) return;
  const resolveValue = (token) => {
    switch (token) {
      case "undefined": return undefined;
      case "false": return false;
      case "true": return true;
      case "null": return null;
      case "emptyStr":
      case "": return "";
      case "emptyObj": return {};
      case "emptyArr": return [];
      case "noopFunc": return () => {};
      case "trueFunc": return () => true;
      case "falseFunc": return () => false;
      case "throwFunc": return () => { throw new Error(); };
      case "noopPromiseResolve": return () => Promise.resolve();
      case "noopPromiseReject": return () => Promise.reject();
      default: {
        if (/^-?\d+(\.\d+)?$/.test(token)) {
          const parsed = Number(token);
          if (Math.abs(parsed) <= 32767) return parsed;
        }
        return token;
      }
    }
  };
  const constant = resolveValue(rawValue ?? "undefined");
  const parts = chain.split(".");
  const apply = (owner, index) => {
    const key = parts[index];
    if (index === parts.length - 1) {
      try {
        Object.defineProperty(owner, key, {
          configurable: true,
          get: () => constant,
          set() {},
        });
      } catch {}
      return;
    }
    let current = owner[key];
    if (current && (typeof current === "object" || typeof current === "function")) {
      apply(current, index + 1);
      return;
    }
    try {
      Object.defineProperty(owner, key, {
        configurable: true,
        get: () => current,
        set(next) {
          current = next;
          if (next && (typeof next === "object" || typeof next === "function")) {
            apply(next, index + 1);
          }
        },
      });
    } catch {}
  };
  apply(window, 0);
}"#;

const SCRIPTLET_ABORT_ON_PROPERTY_READ: &str = r#"function abortOnPropertyRead(chain) {
  if (!chain) return;
  const tag = "magpieAbort" + Math.random().toString(36).slice(2);
  const parts = chain.split(".");
  const abort = () => { throw new ReferenceError(tag); };
  const trap = (owner, index) => {
    const key = parts[index];
    if (index === parts.length - 1) {
      try {
        Object.defineProperty(owner, key, { configurable: true, get: abort, set() {} });
      } catch {}
      return;
    }
    let current = owner[key];
    if (current && (typeof current === "object" || typeof current === "function")) {
      trap(current, index + 1);
      return;
    }
    try {
      Object.defineProperty(owner, key, {
        configurable: true,
        get: () => current,
        set(next) {
          current = next;
          if (next && (typeof next === "object" || typeof next === "function")) {
            trap(next, index + 1);
          }
        },
      });
    } catch {}
  };
  window.addEventListener("error", (event) => {
    if (event.error && String(event.error.message).includes(tag)) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }, true);
  trap(window, 0);
}"#;

const SCRIPTLET_ABORT_ON_PROPERTY_WRITE: &str = r#"function abortOnPropertyWrite(chain) {
  if (!chain) return;
  const tag = "magpieAbort" + Math.random().toString(36).slice(2);
  const parts = chain.split(".");
  const abort = () => { throw new ReferenceError(tag); };
  const trap = (owner, index) => {
    const key = parts[index];
    if (index === parts.length - 1) {
      let current = owner[key];
      try {
        Object.defineProperty(owner, key, { configurable: true, get: () => current, set: abort });
      } catch {}
      return;
    }
    let current = owner[key];
    if (current && (typeof current === "object" || typeof current === "function")) {
      trap(current, index + 1);
      return;
    }
    try {
      Object.defineProperty(owner, key, {
        configurable: true,
        get: () => current,
        set(next) {
          current = next;
          if (next && (typeof next === "object" || typeof next === "function")) {
            trap(next, index + 1);
          }
        },
      });
    } catch {}
  };
  window.addEventListener("error", (event) => {
    if (event.error && String(event.error.message).includes(tag)) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }, true);
  trap(window, 0);
}"#;

const SCRIPTLET_ABORT_CURRENT_SCRIPT: &str = r#"function abortCurrentScript(target, needle, context) {
  if (!target) return;
  const toMatcher = (pattern) => {
    if (!pattern) return () => true;
    const match = pattern.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(pattern);
  };
  const matchesNeedle = toMatcher(needle);
  const matchesContext = toMatcher(context);
  const tag = "magpieAbort" + Math.random().toString(36).slice(2);
  const parts = target.split(".");
  const checkScript = () => {
    const script = document.currentScript;
    if (!(script instanceof HTMLScriptElement)) return;
    const body = script.textContent || script.src || "";
    if (matchesNeedle(body) && matchesContext(script.src || body)) {
      throw new ReferenceError(tag);
    }
  };
  const trap = (owner, index) => {
    const key = parts[index];
    if (index === parts.length - 1) {
      let current = owner[key];
      try {
        Object.defineProperty(owner, key, {
          configurable: true,
          get() { checkScript(); return current; },
          set(next) { checkScript(); current = next; },
        });
      } catch {}
      return;
    }
    let current = owner[key];
    if (current && (typeof current === "object" || typeof current === "function")) {
      trap(current, index + 1);
    }
  };
  window.addEventListener("error", (event) => {
    if (event.error && String(event.error.message).includes(tag)) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }, true);
  trap(window, 0);
}"#;

const SCRIPTLET_NO_WINDOW_OPEN_IF: &str = r#"function noWindowOpenIf(pattern) {
  const inverted = typeof pattern === "string" && pattern.startsWith("!");
  const raw = inverted ? pattern.slice(1) : (pattern || "");
  let matcher = () => true;
  if (raw) {
    const match = raw.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        matcher = (value) => regex.test(value);
      } catch {
        matcher = (value) => value.includes(raw);
      }
    } else {
      matcher = (value) => value.includes(raw);
    }
  }
  const original = window.open;
  window.open = function (...args) {
    const url = String(args[0] || "");
    const hit = matcher(url);
    if (inverted ? !hit : hit) return null;
    return original.apply(this, args);
  };
}"#;

const SCRIPTLET_NO_SETTIMEOUT_IF: &str = r#"function noSetTimeoutIf(needle, delay) {
  const inverted = typeof needle === "string" && needle.startsWith("!");
  const raw = inverted ? needle.slice(1) : (needle || "");
  let matcher = () => true;
  if (raw) {
    const match = raw.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        matcher = (value) => regex.test(value);
      } catch {
        matcher = (value) => value.includes(raw);
      }
    } else {
      matcher = (value) => value.includes(raw);
    }
  }
  const targetDelay = delay !== undefined && delay !== "" && delay !== "*" ? Number(delay) : NaN;
  const original = window.setTimeout;
  window.setTimeout = function (callback, ms, ...rest) {
    const text = typeof callback === "function" ? String(callback) : String(callback || "");
    const delayMatches = Number.isNaN(targetDelay) || Number(ms) === targetDelay;
    const textMatches = matcher(text);
    const shouldBlock = delayMatches && (inverted ? !textMatches : textMatches);
    if (shouldBlock) return 0;
    return original.call(this, callback, ms, ...rest);
  };
}"#;

const SCRIPTLET_NO_SETINTERVAL_IF: &str = r#"function noSetIntervalIf(needle, delay) {
  const inverted = typeof needle === "string" && needle.startsWith("!");
  const raw = inverted ? needle.slice(1) : (needle || "");
  let matcher = () => true;
  if (raw) {
    const match = raw.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        matcher = (value) => regex.test(value);
      } catch {
        matcher = (value) => value.includes(raw);
      }
    } else {
      matcher = (value) => value.includes(raw);
    }
  }
  const targetDelay = delay !== undefined && delay !== "" && delay !== "*" ? Number(delay) : NaN;
  const original = window.setInterval;
  window.setInterval = function (callback, ms, ...rest) {
    const text = typeof callback === "function" ? String(callback) : String(callback || "");
    const delayMatches = Number.isNaN(targetDelay) || Number(ms) === targetDelay;
    const textMatches = matcher(text);
    const shouldBlock = delayMatches && (inverted ? !textMatches : textMatches);
    if (shouldBlock) return 0;
    return original.call(this, callback, ms, ...rest);
  };
}"#;

const SCRIPTLET_ADD_EVENT_LISTENER_DEFUSER: &str = r#"function addEventListenerDefuser(eventPattern, handlerPattern) {
  const toMatcher = (pattern) => {
    if (!pattern) return () => true;
    const match = pattern.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(pattern);
  };
  const matchesEvent = toMatcher(eventPattern);
  const matchesHandler = toMatcher(handlerPattern);
  const original = EventTarget.prototype.addEventListener;
  EventTarget.prototype.addEventListener = function (type, listener, options) {
    const handlerText = typeof listener === "function"
      ? String(listener)
      : (listener && typeof listener.handleEvent === "function" ? String(listener.handleEvent) : "");
    if (matchesEvent(String(type)) && matchesHandler(handlerText)) return;
    return original.call(this, type, listener, options);
  };
}"#;

const SCRIPTLET_NO_FETCH_IF: &str = r#"function noFetchIf(propsToMatch) {
  const pattern = propsToMatch || "";
  const matcher = (() => {
    if (!pattern) return () => true;
    const clean = pattern.replace(/^url:/, "");
    const match = clean.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(clean);
  })();
  const original = window.fetch;
  window.fetch = function (input, init) {
    const url = typeof input === "string" ? input : (input && input.url ? input.url : "");
    if (matcher(url)) {
      return Promise.resolve(new Response("", { status: 200, statusText: "OK" }));
    }
    return original.call(this, input, init);
  };
}"#;

const SCRIPTLET_NO_XHR_IF: &str = r#"function noXhrIf(propsToMatch) {
  const pattern = propsToMatch || "";
  const matcher = (() => {
    if (!pattern) return () => true;
    const clean = pattern.replace(/^url:/, "");
    const match = clean.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(clean);
  })();
  const originalOpen = XMLHttpRequest.prototype.open;
  const originalSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function (method, url, ...rest) {
    this.__magpieBlocked = matcher(String(url || ""));
    return originalOpen.call(this, method, url, ...rest);
  };
  XMLHttpRequest.prototype.send = function (...args) {
    if (this.__magpieBlocked) {
      Object.defineProperty(this, "readyState", { value: 4, configurable: true });
      Object.defineProperty(this, "status", { value: 200, configurable: true });
      Object.defineProperty(this, "responseText", { value: "", configurable: true });
      Object.defineProperty(this, "response", { value: "", configurable: true });
      this.dispatchEvent(new Event("readystatechange"));
      this.dispatchEvent(new Event("load"));
      this.dispatchEvent(new Event("loadend"));
      return;
    }
    return originalSend.apply(this, args);
  };
}"#;

const SCRIPTLET_NOEVAL_IF: &str = r#"function noevalIf(needle) {
  const matcher = (() => {
    if (!needle) return () => true;
    const match = needle.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(needle);
  })();
  const original = window.eval;
  window.eval = function (code) {
    if (matcher(String(code || ""))) return;
    return original.call(this, code);
  };
}"#;

const SCRIPTLET_REMOVE_ATTR: &str = r#"function removeAttr(tokens, selector) {
  if (!tokens) return;
  const attrs = tokens.split(/\s*\|\s*/).filter(Boolean);
  const query = selector || attrs.map((attr) => `[${attr}]`).join(",");
  const clean = () => {
    try {
      document.querySelectorAll(query).forEach((element) => {
        attrs.forEach((attr) => element.removeAttribute(attr));
      });
    } catch {}
  };
  clean();
  new MutationObserver(clean).observe(document.documentElement || document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: attrs,
  });
}"#;

const SCRIPTLET_REMOVE_CLASS: &str = r#"function removeClass(tokens, selector) {
  if (!tokens) return;
  const classes = tokens.split(/\s*\|\s*/).filter(Boolean);
  const query = selector || classes.map((name) => `.${CSS.escape(name)}`).join(",");
  const clean = () => {
    try {
      document.querySelectorAll(query).forEach((element) => {
        classes.forEach((name) => element.classList.remove(name));
      });
    } catch {}
  };
  clean();
  new MutationObserver(clean).observe(document.documentElement || document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class"],
  });
}"#;

const SCRIPTLET_REMOVE_NODE_TEXT: &str = r#"function removeNodeText(nodeName, needle) {
  if (!nodeName || !needle) return;
  const target = nodeName.toUpperCase();
  const matcher = (() => {
    const match = needle.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(needle);
  })();
  const prune = (root) => {
    if (!root || !root.querySelectorAll) return;
    root.querySelectorAll(nodeName).forEach((node) => {
      if (node.nodeName === target && matcher(node.textContent || "")) {
        node.remove();
      }
    });
  };
  prune(document);
  new MutationObserver((records) => {
    records.forEach((record) => {
      record.addedNodes.forEach((node) => {
        if (node.nodeName === target && matcher(node.textContent || "")) {
          node.remove();
        } else if (node instanceof Element) {
          prune(node);
        }
      });
    });
  }).observe(document.documentElement || document, { childList: true, subtree: true });
}"#;

const SCRIPTLET_REMOVE_COOKIE: &str = r#"function removeCookie(needle) {
  const matcher = (() => {
    if (!needle) return () => true;
    const match = needle.match(/^\/(.+)\/([gimsuy]*)$/);
    if (match) {
      try {
        const regex = new RegExp(match[1], match[2]);
        return (value) => regex.test(value);
      } catch {}
    }
    return (value) => value.includes(needle);
  })();
  const expire = () => {
    const host = location.hostname;
    const domains = [host, "." + host];
    document.cookie.split(";").forEach((entry) => {
      const name = entry.split("=")[0].trim();
      if (!name || !matcher(name)) return;
      document.cookie = `${name}=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/`;
      domains.forEach((domain) => {
        document.cookie = `${name}=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/; domain=${domain}`;
      });
    });
  };
  expire();
}"#;

const SCRIPTLET_NOWEBRTC: &str = r#"function nowebrtc() {
  const noop = () => {};
  class StubPeerConnection {
    close() {}
    createDataChannel() { return { close: noop, send: noop }; }
    createOffer() { return Promise.resolve({}); }
    setLocalDescription() { return Promise.resolve(); }
    addEventListener() {}
    removeEventListener() {}
  }
  window.RTCPeerConnection = StubPeerConnection;
  window.webkitRTCPeerConnection = StubPeerConnection;
}"#;

const SCRIPTLET_JSON_PRUNE: &str = r#"function jsonPrune(rawPaths, rawNeedles) {
  if (!rawPaths) return;
  const paths = rawPaths.split(/\s+/).filter(Boolean).map((path) => path.split("."));
  const needles = rawNeedles ? rawNeedles.split(/\s+/).filter(Boolean).map((path) => path.split(".")) : [];
  const hasPath = (root, parts) => {
    let cursor = root;
    for (const part of parts) {
      if (cursor === null || typeof cursor !== "object" || !(part in cursor)) return false;
      cursor = cursor[part];
    }
    return true;
  };
  const deletePath = (root, parts, index) => {
    if (root === null || typeof root !== "object") return;
    const part = parts[index];
    if (part === "*" || part === "[]") {
      Object.keys(root).forEach((key) => {
        if (index === parts.length - 1) delete root[key];
        else deletePath(root[key], parts, index + 1);
      });
      return;
    }
    if (!(part in root)) return;
    if (index === parts.length - 1) {
      delete root[part];
      return;
    }
    deletePath(root[part], parts, index + 1);
  };
  const prune = (value) => {
    if (value === null || typeof value !== "object") return value;
    if (needles.length > 0 && !needles.every((needle) => hasPath(value, needle))) return value;
    paths.forEach((parts) => deletePath(value, parts, 0));
    return value;
  };
  const originalParse = JSON.parse;
  JSON.parse = function (...args) {
    return prune(originalParse.apply(this, args));
  };
  const originalJson = Response.prototype.json;
  Response.prototype.json = function (...args) {
    return originalJson.apply(this, args).then(prune);
  };
}"#;

const SCRIPTLET_HREF_SANITIZER: &str = r#"function hrefSanitizer(selector, source) {
  if (!selector) return;
  const sanitize = () => {
    try {
      document.querySelectorAll(selector).forEach((anchor) => {
        if (!(anchor instanceof HTMLAnchorElement)) return;
        const target = source && source.startsWith("?")
          ? new URL(anchor.href).searchParams.get(source.slice(1))
          : anchor.textContent?.trim();
        if (target && /^https?:\/\//i.test(target)) {
          anchor.href = target;
        }
      });
    } catch {}
  };
  sanitize();
  new MutationObserver(sanitize).observe(document.documentElement || document, { childList: true, subtree: true });
}"#;

fn text_resource(name: &str, aliases: &[&str], kind: MimeType, content: &str) -> Resource {
    Resource {
        name: name.to_owned(),
        aliases: aliases.iter().map(|alias| (*alias).to_owned()).collect(),
        kind: ResourceType::Mime(kind),
        content: STANDARD.encode(content.as_bytes()),
        dependencies: Vec::new(),
        permission: PermissionMask::default(),
    }
}

fn binary_resource(name: &str, aliases: &[&str], kind: MimeType, base64: &str) -> Resource {
    Resource {
        name: name.to_owned(),
        aliases: aliases.iter().map(|alias| (*alias).to_owned()).collect(),
        kind: ResourceType::Mime(kind),
        content: base64.to_owned(),
        dependencies: Vec::new(),
        permission: PermissionMask::default(),
    }
}

fn scriptlet(name: &str, aliases: &[&str], body: &str) -> Resource {
    text_resource(name, aliases, MimeType::ApplicationJavascript, body)
}

fn timer_booster(function: &str, timer: &str) -> String {
    format!(
        r#"function {function}(needle, delay, boost) {{
  const pattern = needle === undefined || needle === "*" ? "" : String(needle);
  const matcher = (() => {{
    const match = pattern.match(/^\/(.+)\/([gimsuy]*)$/);
    if (!match) return (value) => value.includes(pattern);
    try {{
      const regex = new RegExp(match[1], match[2]);
      return (value) => regex.test(value);
    }} catch {{
      return (value) => value.includes(pattern);
    }}
  }})();
  const anyDelay = delay === "*";
  const parsedDelay = parseInt(delay, 10);
  const targetDelay = Number.isFinite(parsedDelay) ? parsedDelay : 1000;
  const parsedBoost = parseFloat(boost);
  const factor = Number.isFinite(parsedBoost) ? Math.min(Math.max(parsedBoost, 0.001), 50) : 0.05;
  const original = window.{timer};
  window.{timer} = function (callback, ms, ...rest) {{
    const delayMatches = anyDelay || Number(ms) === targetDelay;
    const boosted = delayMatches && matcher(String(callback));
    return original.call(this, callback, boosted ? ms * factor : ms, ...rest);
  }};
}}"#
    )
}

fn storage_item_setter(function: &str, storage: &str) -> String {
    format!(
        r#"function {function}(key, value) {{
  if (!key) return;
  try {{
    if (value === "$remove$") {{
      window.{storage}.removeItem(key);
    }} else {{
      window.{storage}.setItem(key, value ?? "");
    }}
  }} catch {{}}
}}"#
    )
}

pub fn bundle() -> Vec<Resource> {
    vec![
        text_resource(
            "noopjs",
            &["noop.js", "empty"],
            MimeType::ApplicationJavascript,
            NOOP_JS,
        ),
        text_resource("nooptext", &["noop.txt"], MimeType::TextPlain, ""),
        text_resource("noop.css", &["noopcss"], MimeType::TextCss, ""),
        text_resource("noopjson", &["noop.json"], MimeType::ApplicationJson, "{}"),
        text_resource("noopframe", &["noop.html"], MimeType::TextHtml, NOOP_HTML),
        text_resource(
            "noop-vmap1.xml",
            &[
                "noop-vmap1.0.xml",
                "noopvast-2.0",
                "noopvast-3.0",
                "noopvast-4.0",
            ],
            MimeType::TextXml,
            NOOP_VAST,
        ),
        binary_resource(
            "1x1.gif",
            &["1x1-transparent.gif"],
            MimeType::ImageGif,
            TRANSPARENT_GIF_BASE64,
        ),
        binary_resource(
            "2x2.png",
            &[
                "2x2-transparent.png",
                "3x2.png",
                "32x32.png",
                "32x32-transparent.png",
            ],
            MimeType::ImagePng,
            TRANSPARENT_PNG_BASE64,
        ),
        binary_resource(
            "noop-0.1s.mp3",
            &["noopmp3-0.1s"],
            MimeType::AudioMp3,
            SILENT_MP3_BASE64,
        ),
        binary_resource(
            "noop-1s.mp4",
            &["noopmp4-1s"],
            MimeType::VideoMp4,
            SILENT_MP4_BASE64,
        ),
        text_resource(
            "googlesyndication_adsbygoogle.js",
            &["googlesyndication.com/adsbygoogle.js"],
            MimeType::ApplicationJavascript,
            ADSBYGOOGLE_JS,
        ),
        text_resource(
            "googletagservices_gpt.js",
            &["googletagservices.com/gpt.js"],
            MimeType::ApplicationJavascript,
            GPT_JS,
        ),
        text_resource(
            "googletagmanager_gtm.js",
            &["googletagmanager.com/gtm.js"],
            MimeType::ApplicationJavascript,
            GTM_JS,
        ),
        text_resource(
            "google-analytics_analytics.js",
            &[
                "google-analytics.com/analytics.js",
                "google-analytics_ga.js",
                "google-analytics.com/ga.js",
            ],
            MimeType::ApplicationJavascript,
            ANALYTICS_JS,
        ),
        text_resource(
            "google-ima.js",
            &["imasdk.googleapis.com/js/sdkloader/ima3.js"],
            MimeType::ApplicationJavascript,
            IMA_JS,
        ),
        text_resource(
            "amazon_apstag.js",
            &[],
            MimeType::ApplicationJavascript,
            APSTAG_JS,
        ),
        text_resource(
            "prebid-ads.js",
            &[],
            MimeType::ApplicationJavascript,
            PREBID_ADS_JS,
        ),
        text_resource(
            "fuckadblock.js-3.2.0",
            &["nobab.js", "nobab2.js"],
            MimeType::ApplicationJavascript,
            FUCKADBLOCK_JS,
        ),
        text_resource(
            "fingerprint2.js",
            &["fingerprint3.js"],
            MimeType::ApplicationJavascript,
            FINGERPRINT2_JS,
        ),
        scriptlet("set-constant.js", &["set.js"], SCRIPTLET_SET_CONSTANT),
        scriptlet(
            "abort-on-property-read.js",
            &["aopr.js"],
            SCRIPTLET_ABORT_ON_PROPERTY_READ,
        ),
        scriptlet(
            "abort-on-property-write.js",
            &["aopw.js"],
            SCRIPTLET_ABORT_ON_PROPERTY_WRITE,
        ),
        scriptlet(
            "abort-current-script.js",
            &["acs.js", "abort-current-inline-script.js", "acis.js"],
            SCRIPTLET_ABORT_CURRENT_SCRIPT,
        ),
        scriptlet(
            "no-window-open-if.js",
            &["nowoif.js"],
            SCRIPTLET_NO_WINDOW_OPEN_IF,
        ),
        scriptlet(
            "no-setTimeout-if.js",
            &["nostif.js", "setTimeout-defuser.js"],
            SCRIPTLET_NO_SETTIMEOUT_IF,
        ),
        scriptlet(
            "nano-setTimeout-booster.js",
            &["nano-stb.js"],
            &timer_booster("nanoSetTimeoutBooster", "setTimeout"),
        ),
        scriptlet(
            "no-setInterval-if.js",
            &["nosiif.js", "setInterval-defuser.js"],
            SCRIPTLET_NO_SETINTERVAL_IF,
        ),
        scriptlet(
            "nano-setInterval-booster.js",
            &["nano-sib.js"],
            &timer_booster("nanoSetIntervalBooster", "setInterval"),
        ),
        scriptlet(
            "addEventListener-defuser.js",
            &["aeld.js", "prevent-addEventListener.js"],
            SCRIPTLET_ADD_EVENT_LISTENER_DEFUSER,
        ),
        scriptlet(
            "no-fetch-if.js",
            &["prevent-fetch.js"],
            SCRIPTLET_NO_FETCH_IF,
        ),
        scriptlet("no-xhr-if.js", &["prevent-xhr.js"], SCRIPTLET_NO_XHR_IF),
        scriptlet("noeval-if.js", &["prevent-eval-if.js"], SCRIPTLET_NOEVAL_IF),
        scriptlet("remove-attr.js", &["ra.js"], SCRIPTLET_REMOVE_ATTR),
        scriptlet("remove-class.js", &["rc.js"], SCRIPTLET_REMOVE_CLASS),
        scriptlet(
            "remove-node-text.js",
            &["rmnt.js"],
            SCRIPTLET_REMOVE_NODE_TEXT,
        ),
        scriptlet(
            "set-local-storage-item.js",
            &[],
            &storage_item_setter("setLocalStorageItem", "localStorage"),
        ),
        scriptlet(
            "set-session-storage-item.js",
            &[],
            &storage_item_setter("setSessionStorageItem", "sessionStorage"),
        ),
        scriptlet(
            "remove-cookie.js",
            &["cookie-remover.js"],
            SCRIPTLET_REMOVE_COOKIE,
        ),
        scriptlet("nowebrtc.js", &[], SCRIPTLET_NOWEBRTC),
        scriptlet("json-prune.js", &[], SCRIPTLET_JSON_PRUNE),
        scriptlet("href-sanitizer.js", &[], SCRIPTLET_HREF_SANITIZER),
    ]
}
