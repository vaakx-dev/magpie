const fs = require("node:fs");
const vm = require("node:vm");

const { background, probe } = JSON.parse(fs.readFileSync(0, "utf8"));
const PAGE = "https://site.example/";
const AD_HOST = "ads.example";
const SCRIPTLET = "window.scriptletRan = true;";
const TOP_FRAME = 0;

class Event {
  listeners = [];

  addListener(listener) {
    this.listeners.push(listener);
  }

  fire(...details) {
    return this.listeners.map((listener) => listener(...details));
  }
}

const calls = [];
const record = (api) => (...details) => {
  calls.push({ api, details });
  return Promise.resolve();
};
const settle = () => new Promise((resolve) => setImmediate(resolve));

const fakeBlocker = () => {
  const memory = new WebAssembly.Memory({ initial: 1 });
  const decoder = new TextDecoder();
  const encoder = new TextEncoder();
  let snapshotLoaded = false;
  const take = (length) => decoder.decode(new Uint8Array(memory.buffer, 0, length));
  const give = (text) => encoder.encodeInto(text, new Uint8Array(memory.buffer)).written;
  const cosmetics = () => ({
    css: snapshotLoaded ? ".ad { display: none !important; }" : "",
    script: snapshotLoaded ? SCRIPTLET : "",
    procedural: [],
    generichide: false,
  });
  return {
    memory,
    exchange: () => 0,
    load_snapshot: () => {
      snapshotLoaded = true;
      return 1;
    },
    check_request: (length) => give(new URL(take(length).split("\n")[0]).hostname === AD_HOST ? "B" : ""),
    page_cosmetics: () => give(JSON.stringify(cosmetics())),
    class_id_css: () => 0,
  };
};

const port = { onMessage: new Event(), postMessage: record("port.postMessage") };
const tabs = [{ id: 1, incognito: false }];

const browser = {
  runtime: {
    connectNative: () => port,
    sendNativeMessage: (_, { url }) => Promise.resolve(url),
    onMessage: new Event(),
  },
  tabs: {
    get: (tabId) => Promise.resolve(tabs.find(({ id }) => id === tabId)),
    query: () => Promise.resolve(tabs),
    insertCSS: record("tabs.insertCSS"),
    executeScript: record("tabs.executeScript"),
    sendMessage: record("tabs.sendMessage"),
    onCreated: new Event(),
    onRemoved: new Event(),
  },
  webNavigation: {
    getFrame: () => Promise.resolve({ url: PAGE }),
    getAllFrames: () => Promise.resolve([{ frameId: TOP_FRAME, url: PAGE }]),
    onCommitted: new Event(),
  },
  webRequest: {
    onBeforeRequest: new Event(),
    onBeforeSendHeaders: new Event(),
  },
  scripting: {
    executeScript: record("scripting.executeScript"),
    registerContentScripts: record("scripting.registerContentScripts"),
    updateContentScripts: record("scripting.updateContentScripts"),
    unregisterContentScripts: record("scripting.unregisterContentScripts"),
    getRegisteredContentScripts: () => Promise.resolve([]),
  },
  contentScripts: {
    register: async (options) => {
      await settle();
      calls.push({ api: "contentScripts.register", details: [options] });
      return { unregister: record("contentScripts.unregister") };
    },
  },
};

const request = (details) =>
  Promise.resolve(
    browser.webRequest.onBeforeRequest.listeners[0]({
      tabId: 1,
      frameId: TOP_FRAME,
      parentFrameId: -1,
      method: "GET",
      incognito: false,
      documentUrl: PAGE,
      ...details,
    }),
  );

const commit = (details) => Promise.all(browser.webNavigation.onCommitted.listeners.map((listener) => listener({ tabId: 1, frameId: TOP_FRAME, url: PAGE, ...details })));

const ask = (message, frameId = TOP_FRAME) =>
  browser.runtime.onMessage.listeners[0](message, { tab: { id: 1, incognito: false }, frameId, url: PAGE });

const loadSnapshot = async () => {
  port.onMessage.fire({ kind: "snapshot", snapshot: "AAAA" });
  for (let round = 0; round < 10; round += 1) await settle();
};

const run = async () => {
  const context = vm.createContext({
    browser,
    console,
    URL,
    TextEncoder,
    TextDecoder,
    fetch: () => Promise.resolve({ arrayBuffer: () => Promise.resolve(new ArrayBuffer(0)) }),
    WebAssembly: { instantiate: () => Promise.resolve({ instance: { exports: fakeBlocker() } }) },
    setTimeout: (callback) => setImmediate(callback),
  });
  vm.runInContext(background, context);
  port.onMessage.fire({ kind: "blocking", enabled: true, paused: [], privatePaused: [] });
  const scenario = { PAGE, SCRIPTLET, calls, request, commit, ask, loadSnapshot, settle };
  const seen = await vm.runInNewContext(`(async () => (${probe}))()`, scenario);
  process.stdout.write(JSON.stringify(seen ?? null));
};

run();
