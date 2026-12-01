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
let paused = new Set();
let privatePaused = new Set();
let focus = {};
let sponsorBlock;
let filtering = false;
let youtube = Promise.resolve();
const filters = Promise.withResolvers();
const configured = Promise.withResolvers();
const incognitoByTab = new Map();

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
  blocker.load_snapshot(written);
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

const runScriptlet = (tabId, frameId, source) => {
  if (!source) return;
  browser.scripting
    .executeScript({
      target: { tabId, frameIds: [frameId] },
      world: "MAIN",
      injectImmediately: true,
      func: (code) => {
        try {
          (0, eval)(code);
        } catch {}
      },
      args: [source],
    })
    .catch(() => {});
};

const hide = async (details) => {
  const { tabId, frameId, url } = details;
  if (!WEB_PAGE.test(url)) return;
  const [page, privateTab] = await Promise.all([framePage(details), incognito(tabId), filters.promise]);
  if (!active(page, privateTab)) return;
  const cosmetics = pageCosmetics(url);
  if (cosmetics.css) {
    browser.tabs.insertCSS(tabId, { code: cosmetics.css, frameId, cssOrigin: "user", runAt: "document_start" });
  }
  if (cosmetics.script) {
    runScriptlet(tabId, frameId, cosmetics.script);
  }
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
      paused = new Set(message.paused);
      privatePaused = new Set(message.privatePaused);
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
        .then(() => load(message.snapshot))
        .catch(console.error)
        .finally(filters.resolve);
      return;
  }
});

filters.promise.then(() => {
  filtering = true;
});
Promise.all([instantiated, configured.promise]).then(() => port.postMessage({ kind: "ready" }));

const decision = (details) =>
  active(requestPage(details), details.incognito) ? checkRequest(details) : {};

const decide = (details) => (filtering ? decision(details) : filters.promise.then(() => decision(details)));

const cleanNavigation = ({ url, method }) => {
  if (method !== "GET" || !WEB_PAGE.test(url)) return undefined;
  return browser.runtime
    .sendNativeMessage(NATIVE_APP, { kind: "clean", url })
    .then((cleaned) => (cleaned === url ? {} : { redirectUrl: cleaned }))
    .catch(() => ({}));
};

browser.webRequest.onBeforeRequest.addListener(
  (details) => (details.type === "main_frame" ? cleanNavigation(details) : decide(details)),
  { urls: ["<all_urls>"] },
  ["blocking"],
);

browser.runtime.onMessage.addListener(async (message, sender) => {
  const tab = sender.tab;
  const url = sender.url;
  if (!tab || !url || !WEB_PAGE.test(url)) return;
  await filters.promise;
  const page = await framePage({ tabId: tab.id, frameId: sender.frameId ?? TOP_FRAME, url });
  if (!active(page, tab.incognito)) return { procedural: [], generichide: true };
  if (message.kind === "cosmetic:init") {
    const cosmetics = pageCosmetics(url);
    return { procedural: cosmetics.procedural, generichide: cosmetics.generichide };
  }
  if (message.kind === "cosmetic:names") {
    const code = classIdCss(url, message.classes || [], message.ids || []);
    if (code) {
      browser.tabs.insertCSS(tab.id, { code, frameId: sender.frameId, cssOrigin: "user" });
    }
  }
});

browser.tabs.onCreated.addListener((tab) => incognitoByTab.set(tab.id, Promise.resolve(tab.incognito)));
browser.tabs.onRemoved.addListener((tabId) => incognitoByTab.delete(tabId));
browser.webNavigation.onCommitted.addListener(hide);
browser.webNavigation.onCommitted.addListener(injectYoutube);
browser.webNavigation.onCommitted.addListener((details) => inject(focus.script, details));
browser.webNavigation.onCommitted.addListener((details) => inject(sponsorBlock, details));
