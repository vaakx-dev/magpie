const NATIVE_APP = "magpie";
const BLOCKER = "magpie_blocker.wasm";
const MAX_UTF8_BYTES_PER_CHAR = 3;
const BASE64_BYTES_PER_CHAR = 3 / 4;
const FIELD_SEPARATOR = "\n";
const BLOCK_PREFIX = "B";
const REDIRECT_PREFIX = "R";
const WEB_PAGE = /^https?:/;
const WWW = /^www\./;
const TOP_FRAME = 0;
const STARTUP_TIMEOUT_MS = 1500;
const SCRIPTLET_POLICY = "magpie-scriptlets";
const COLLAPSIBLE = new Set(["image", "imageset", "media", "object", "sub_frame"]);
const YOUTUBE_SITES = {
  "youtube.com": ["*://youtube.com/*", "*://www.youtube.com/*"],
  "m.youtube.com": ["*://m.youtube.com/*"],
};
const YOUTUBE_SCRIPT = {
  id: "youtube",
  js: ["youtube.js"],
  runAt: "document_start",
  world: "MAIN",
  persistAcrossSessions: false,
};

const encoder = new TextEncoder();
const decoder = new TextDecoder();
let blocker;
let blocking = true;
let referrerPolicy = "default";
let paused = new Set();
let privatePaused = new Set();
let focus = {};
let sponsorBlock;
let filtering = false;
let youtube = Promise.resolve();
const filters = Promise.withResolvers();
const configured = Promise.withResolvers();
const incognitoByTab = new Map();
let scriptletsByHost = new Map();
const blockedByTab = new Map();
const counts = new Map();
const categories = new Map([["script", "scripts"], ["image", "images"], ["imageset", "images"], ["sub_frame", "frames"]]);

const exchange = (length) => {
  const pointer = blocker.exchange(length);
  return new Uint8Array(blocker.memory.buffer, pointer, length);
};

const write = (text) => encoder.encodeInto(text, exchange(text.length * MAX_UTF8_BYTES_PER_CHAR)).written;

const read = (length) => (length > 0 ? decoder.decode(exchange(length)) : "");

const instantiated = fetch(BLOCKER)
  .then((response) => response.arrayBuffer())
  .then((module) => WebAssembly.instantiate(module))
  .then(({ instance }) => {
    blocker = instance.exports;
  })
  .catch(console.error);

const startupTimeout = new Promise((resolve) => setTimeout(resolve, STARTUP_TIMEOUT_MS));
Promise.all([instantiated, startupTimeout]).then(filters.resolve);

const load = (snapshot) => {
  const { written } = exchange(Math.ceil(snapshot.length * BASE64_BYTES_PER_CHAR)).setFromBase64(snapshot);
  return Boolean(blocker.load_snapshot(written));
};

const site = (url) => (WEB_PAGE.test(url) ? new URL(url).hostname.replace(WWW, "") : undefined);

const pausedIn = (incognito) => (incognito ? privatePaused : paused);

const incognito = (tabId) => {
  if (!incognitoByTab.has(tabId)) incognitoByTab.set(tabId, browser.tabs.get(tabId).then((tab) => tab.incognito));
  return incognitoByTab.get(tabId);
};

const domains = (host) => host.split(".").map((_, index, labels) => labels.slice(index).join("."));

const pausedOn = (names, host) => host !== undefined && domains(host).some((domain) => names.has(domain));

const active = (page, incognito) => blocking && blocker !== undefined && !pausedOn(pausedIn(incognito), site(page));

const requestPage = ({ frameAncestors, documentUrl, originUrl }) => frameAncestors?.at(-1)?.url ?? documentUrl ?? originUrl ?? "";

const framePage = ({ tabId, frameId, url }) =>
  frameId === TOP_FRAME
    ? Promise.resolve(url)
    : browser.webNavigation.getFrame({ tabId, frameId: TOP_FRAME }).then((frame) => frame?.url ?? url);

const checkRequest = ({ url, documentUrl, originUrl, type, method }) => {
  const request = [url, documentUrl ?? originUrl ?? "", type, method].join(FIELD_SEPARATOR);
  const result = read(blocker.check_request(write(request)));
  if (result === BLOCK_PREFIX) return { cancel: true };
  if (result.startsWith(REDIRECT_PREFIX)) return { redirectUrl: result.slice(REDIRECT_PREFIX.length) };
  return {};
};

const pageCosmetics = (url) => {
  const raw = read(blocker.page_cosmetics(write(url)));
  if (!raw) return { css: "", script: "", procedural: [], generichide: false };
  try {
    return JSON.parse(raw);
  } catch {
    return { css: "", script: "", procedural: [], generichide: false };
  }
};

const classIdCss = (page, classes, ids) => {
  const payload = JSON.stringify({ page, classes, ids });
  return read(blocker.class_id_css(write(payload)));
};

const pageRunner = (code) => `(() => {
  const page = window.wrappedJSObject;
  const source = ${JSON.stringify(code)};
  const trusted = () => {
    try {
      const policy = cloneInto({ createScript: (text) => text }, window, { cloneFunctions: true });
      return page.trustedTypes.createPolicy(${JSON.stringify(SCRIPTLET_POLICY)}, policy).createScript(source);
    } catch {
      return source;
    }
  };
  page.eval(trusted());
})();`;

const registerScriptlets = (host, code) =>
  code
    ? browser.contentScripts
        .register({ matches: [`*://${host}/*`], js: [{ code: pageRunner(code) }], runAt: "document_start", allFrames: true })
        .catch(console.error)
    : Promise.resolve();

const scriptletsFor = (host, url) => {
  if (!scriptletsByHost.has(host)) scriptletsByHost.set(host, registerScriptlets(host, pageCosmetics(url).script));
  return scriptletsByHost.get(host);
};

const unregister = (registration) => registration.then((registered) => registered?.unregister());

const withdrawScriptlets = (host) => {
  const registration = scriptletsByHost.get(host);
  scriptletsByHost.delete(host);
  return registration && unregister(registration);
};

const withdrawAllScriptlets = () => {
  scriptletsByHost.forEach(unregister);
  scriptletsByHost = new Map();
};

const documentPage = (details) => (details.type === "main_frame" ? details.url : requestPage(details));

const prepareScriptlets = (details) => {
  if (!WEB_PAGE.test(details.url)) return undefined;
  const host = new URL(details.url).hostname;
  return active(documentPage(details), details.incognito) ? scriptletsFor(host, details.url) : withdrawScriptlets(host);
};

const frameCosmetics = async (details) => {
  if (!WEB_PAGE.test(details.url)) return undefined;
  const [page, privateTab] = await Promise.all([framePage(details), incognito(details.tabId), filters.promise]);
  return active(page, privateTab) ? pageCosmetics(details.url) : undefined;
};

const style = ({ tabId, frameId }, css) => {
  if (css) browser.tabs.insertCSS(tabId, { code: css, frameId, cssOrigin: "user", runAt: "document_start" });
};

const runScriptlets = ({ tabId, frameId }, code) => {
  if (code) browser.tabs.executeScript(tabId, { code: pageRunner(code), frameId, runAt: "document_start" }).catch(() => {});
};

const restyle = async (details) => {
  const cosmetics = await frameCosmetics(details);
  if (cosmetics) style(details, cosmetics.css);
  return cosmetics;
};

const hide = async (details) => {
  const cosmetics = await restyle(details);
  if (!cosmetics) return;
  const host = new URL(details.url).hostname;
  if (!scriptletsByHost.has(host)) runScriptlets(details, cosmetics.script);
  scriptletsFor(host, details.url);
};

const refreshFrame = async (details) => {
  browser.tabs.sendMessage(details.tabId, { kind: "cosmetic:refresh" }, { frameId: details.frameId }).catch(() => {});
  if (await restyle(details)) scriptletsFor(new URL(details.url).hostname, details.url);
};

const refreshTab = (tabId) =>
  browser.webNavigation
    .getAllFrames({ tabId })
    .then((frames) => frames.forEach(({ frameId, url }) => refreshFrame({ tabId, frameId, url })));

const refreshPages = () => {
  withdrawAllScriptlets();
  return browser.tabs.query({}).then((tabs) => tabs.forEach(({ id }) => refreshTab(id)));
};

const blockedIn = (tabId, frameId) => {
  if (!blockedByTab.has(tabId)) blockedByTab.set(tabId, new Map());
  const frames = blockedByTab.get(tabId);
  if (!frames.has(frameId)) frames.set(frameId, new Set());
  return frames.get(frameId);
};

const forgetBlocked = ({ tabId, frameId }) => blockedByTab.get(tabId)?.delete(frameId);

const collapse = ({ tabId, frameId, parentFrameId, type, url }) => {
  if (tabId < 0 || !COLLAPSIBLE.has(type)) return;
  const owner = type === "sub_frame" ? parentFrameId : frameId;
  blockedIn(tabId, owner).add(url);
  browser.tabs.sendMessage(tabId, { kind: "cosmetic:collapse", url }, { frameId: owner }).catch(() => {});
};

const inject = (code, { tabId, frameId, url }) => {
  if (code && WEB_PAGE.test(url)) browser.tabs.executeScript(tabId, { code, frameId, runAt: "document_start" });
};

const youtubeOn = (name, incognito) => blocking && !pausedOn(pausedIn(incognito), name);

const youtubeEverywhere = (name) => youtubeOn(name, false) && youtubeOn(name, true);

const youtubeMatches = () =>
  Object.entries(YOUTUBE_SITES)
    .filter(([name]) => youtubeEverywhere(name))
    .flatMap(([, matches]) => matches);

const injectYoutube = async ({ tabId, frameId, url }) => {
  const name = site(url);
  if (frameId !== TOP_FRAME || !Object.hasOwn(YOUTUBE_SITES, name) || youtubeEverywhere(name)) return;
  if (!youtubeOn(name, await incognito(tabId))) return;
  browser.scripting
    .executeScript({ target: { tabId, frameIds: [frameId] }, world: "MAIN", injectImmediately: true, files: YOUTUBE_SCRIPT.js })
    .catch(() => {});
};

const registerYoutube = (registered, matches) => {
  if (registered && matches.length > 0) return browser.scripting.updateContentScripts([{ id: YOUTUBE_SCRIPT.id, matches }]);
  if (registered) return browser.scripting.unregisterContentScripts({ ids: [YOUTUBE_SCRIPT.id] });
  if (matches.length > 0) return browser.scripting.registerContentScripts([{ ...YOUTUBE_SCRIPT, matches }]);
  return Promise.resolve();
};

const youtubeRegistered = () =>
  browser.scripting.getRegisteredContentScripts({ ids: [YOUTUBE_SCRIPT.id] }).then((scripts) => scripts.length > 0);

const syncYoutube = () => {
  const matches = youtubeMatches();
  youtube = youtube
    .then(youtubeRegistered)
    .then((registered) => registerYoutube(registered, matches))
    .catch(console.error);
  return youtube;
};

const refocus = (tabs) => {
  tabs.filter(({ url }) => WEB_PAGE.test(url)).forEach(({ id }) => browser.tabs.executeScript(id, { code: focus.update }));
};

const port = browser.runtime.connectNative(NATIVE_APP);
port.onMessage.addListener((message) => {
  switch (message.kind) {
    case "blocking":
      blocking = message.enabled;
      referrerPolicy = message.referrerPolicy ?? "default";
      paused = new Set(message.paused);
      privatePaused = new Set(message.privatePaused);
      withdrawAllScriptlets();
      if (!blocking) filters.resolve();
      syncYoutube().then(configured.resolve);
      return;
    case "focus":
      focus = message;
      if (focus.update) browser.tabs.query({}).then(refocus);
      return;
    case "sponsorblock":
      sponsorBlock = message.script;
      return;
    case "snapshot":
      instantiated
        .then(() => load(message.snapshot) && refreshPages())
        .catch(console.error)
        .finally(filters.resolve);
      return;
  }
});

filters.promise.then(() => {
  filtering = true;
});
Promise.all([instantiated, configured.promise]).then(() => port.postMessage({ kind: "ready" }));

const decision = (details) => {
  if (!active(requestPage(details), details.incognito)) return {};
  const result = checkRequest(details);
  if (result.cancel) {
    collapse(details);
    const totals = counts.get(details.tabId);
    if (totals) totals[categories.get(details.type) ?? "other"]++;
  }
  return result;
};

const frameDecision = async (details) => {
  forgetBlocked(details);
  const result = decision(details);
  if (!result.cancel) await prepareScriptlets(details);
  return result;
};

const afterFilters = (decide, details) => (filtering ? decide(details) : filters.promise.then(() => decide(details)));

const cleanNavigation = ({ url, method }) => {
  if (method !== "GET" || !WEB_PAGE.test(url)) return undefined;
  return browser.runtime
    .sendNativeMessage(NATIVE_APP, { kind: "clean", url })
    .then((cleaned) => (cleaned === url ? {} : { redirectUrl: cleaned }))
    .catch(() => ({}));
};

const navigate = (details) => {
  blockedByTab.delete(details.tabId);
  counts.set(details.tabId, { scripts: 0, images: 0, frames: 0, other: 0 });
  return Promise.all([cleanNavigation(details), afterFilters(prepareScriptlets, details)]).then(([cleaned]) => cleaned);
};

const request = (details) => {
  switch (details.type) {
    case "main_frame":
      return navigate(details);
    case "sub_frame":
      return afterFilters(frameDecision, details);
    default:
      return afterFilters(decision, details);
  }
};

const trimReferer = (details) => {
  if (referrerPolicy === "default" || !details.requestHeaders) return {};
  let targetOrigin;
  try {
    targetOrigin = new URL(details.url).origin;
  } catch {
    return {};
  }
  let changed = false;
  const headers = [];
  for (const header of details.requestHeaders) {
    if (header.name.toLowerCase() !== "referer" || !header.value) {
      headers.push(header);
      continue;
    }
    let refererUrl;
    try {
      refererUrl = new URL(header.value);
    } catch {
      headers.push(header);
      continue;
    }
    if (refererUrl.origin === targetOrigin) {
      headers.push(header);
      continue;
    }
    changed = true;
    if (referrerPolicy === "origin") {
      headers.push({ name: header.name, value: `${refererUrl.origin}/` });
    }
  }
  return changed ? { requestHeaders: headers } : {};
};

browser.webRequest.onBeforeRequest.addListener(
  request,
  { urls: ["<all_urls>"] },
  ["blocking"],
);

browser.webRequest.onBeforeSendHeaders.addListener(
  trimReferer,
  { urls: ["<all_urls>"] },
  ["blocking", "requestHeaders"],
);

browser.runtime.onMessage.addListener(async (message, sender) => {
  const tab = sender.tab;
  const url = sender.url;
  if (!tab || !url || !WEB_PAGE.test(url)) return;
  if (message.kind === "breakdown") return counts.get(tab.id);
  await filters.promise;
  const page = await framePage({ tabId: tab.id, frameId: sender.frameId ?? TOP_FRAME, url });
  if (!active(page, tab.incognito)) return { procedural: [], generichide: true, blocked: [] };
  if (message.kind === "cosmetic:init") {
    const cosmetics = pageCosmetics(url);
    const blocked = [...blockedIn(tab.id, sender.frameId ?? TOP_FRAME)];
    return { procedural: cosmetics.procedural, generichide: cosmetics.generichide, blocked };
  }
  if (message.kind === "cosmetic:names") {
    const code = classIdCss(url, message.classes || [], message.ids || []);
    if (code) {
      browser.tabs.insertCSS(tab.id, { code, frameId: sender.frameId, cssOrigin: "user" });
    }
  }
});

browser.tabs.onCreated.addListener((tab) => incognitoByTab.set(tab.id, Promise.resolve(tab.incognito)));
browser.tabs.onRemoved.addListener((tabId) => {
  incognitoByTab.delete(tabId);
  blockedByTab.delete(tabId);
  counts.delete(tabId);
});
browser.webNavigation.onCommitted.addListener(hide);
browser.webNavigation.onCommitted.addListener(injectYoutube);
browser.webNavigation.onCommitted.addListener((details) => inject(focus.script, details));
browser.webNavigation.onCommitted.addListener((details) => inject(sponsorBlock, details));
