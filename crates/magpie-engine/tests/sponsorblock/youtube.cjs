const fs = require("node:fs");
const vm = require("node:vm");

const { script, probe } = JSON.parse(fs.readFileSync(0, "utf8"));

class Element {
  constructor(tag) {
    this.tag = tag;
    this.className = "";
    this.textContent = "";
    this.style = {};
    this.children = [];
    this.listeners = new Map();
    this.parent = null;
  }

  appendChild(child) {
    child.parent = this;
    this.children.push(child);
    return child;
  }

  append(...nodes) {
    nodes.forEach((node) => this.appendChild(node));
  }

  remove() {
    if (!this.parent) return;
    this.parent.children = this.parent.children.filter((child) => child !== this);
    this.parent = null;
  }

  addEventListener(type, listener) {
    const list = this.listeners.get(type) ?? [];
    list.push(listener);
    this.listeners.set(type, list);
  }

  click() {
    (this.listeners.get("click") ?? []).forEach((listener) => listener());
  }

  closest(selector) {
    if (selector === "#movie_player, #shorts-player") return player;
    if (selector === ".ad-showing") return adShowing ? player : null;
    return null;
  }

  querySelector(selector) {
    if (selector === ".ytp-progress-bar") return progressBar;
    return null;
  }
}

class HTMLVideoElement extends Element {
  constructor() {
    super("video");
    this.duration = 100;
    this.ended = false;
    this.seeking = false;
    this._time = 0;
  }

  get currentTime() {
    return this._time;
  }

  set currentTime(value) {
    const clamped =
      Number.isFinite(this.duration) && this.duration > 0
        ? Math.min(Math.max(0, value), this.duration)
        : value;
    this._time = clamped;
    seeks.push(clamped);
  }
}

const seeks = [];
let toasts = 0;
let lastToast = null;
let adShowing = false;

const progressBar = new Element("div");
const player = new Element("div");
const baseAppend = player.appendChild.bind(player);
player.appendChild = (child) => {
  toasts += 1;
  lastToast = child;
  return baseAppend(child);
};

const video = new HTMLVideoElement();
const docListeners = new Map();
const location = { hostname: "www.youtube.com", href: "https://www.youtube.com/watch?v=dQw4w9WgXcQ" };

const document = {
  readyState: "complete",
  addEventListener(type, listener) {
    const list = docListeners.get(type) ?? [];
    list.push(listener);
    docListeners.set(type, list);
  },
  querySelector(selector) {
    if (selector === "#movie_player video, #shorts-player video") return video;
    return null;
  },
  querySelectorAll(selector) {
    if (selector === ".magpie-sponsorblock-marker") return [...progressBar.children];
    return [];
  },
  getElementById() {
    return null;
  },
  createElement(tag) {
    return new Element(tag);
  },
};

let receiveReply = null;
let lastRequest = null;

const connect = (receive) => {
  receiveReply = receive;
  return (message) => {
    lastRequest = message;
  };
};

const windowObj = {
  location,
  document,
  HTMLVideoElement,
  setTimeout: () => 1,
  clearTimeout: () => {},
};
windowObj.window = windowObj;
windowObj.top = windowObj;

const context = vm.createContext(windowObj);
const init = vm.runInContext(`(${script})`, context);
init(connect);

const deliver = (skips, notice = true) => {
  receiveReply({
    kind: "magpie_sponsorblock_segments",
    request: lastRequest.request,
    notice,
    skips,
  });
};

const tick = (time) => {
  if (time !== undefined) video._time = time;
  (docListeners.get("timeupdate") ?? []).forEach((listener) => listener({ target: video }));
};

const clickUnskip = () => {
  const button = lastToast?.children.find((child) => child.tag === "button");
  if (!button) throw new Error("no unskip button visible");
  button.click();
};

const navigate = (href) => {
  location.href = href;
  (docListeners.get("yt-navigate-finish") ?? []).forEach((listener) => listener({}));
};

const scenario = {
  video,
  seeks,
  deliver,
  tick,
  clickUnskip,
  navigate,
  getToasts: () => toasts,
  getMarkers: () => progressBar.children.map((m) => ({ left: m.style.left, width: m.style.width })),
  setAdShowing: (value) => {
    adShowing = value;
  },
};

const result = vm.runInNewContext(`(() => { ${probe} })()`, scenario);
process.stdout.write(JSON.stringify(result ?? null));
