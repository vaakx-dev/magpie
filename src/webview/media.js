(send) => {
  if (!send) return;
  const BATCH_MS = 50;
  const PROGRESS_MS = 1000;
  const WATCHED_EVENTS = ["play", "pause", "ended", "emptied", "loadedmetadata", "durationchange", "seeked"];
  const handlers = new Map();
  const watched = new WeakSet();
  let current = null;
  let sent = "";
  let queued = false;
  let lastProgress = 0;

  const seconds = (value) => (Number.isFinite(value) && value >= 0 ? Math.floor(value) : null);
  const parseSize = (sizes) => {
    const match = typeof sizes === "string" && sizes.match(/(\d+)x(\d+)/i);
    return match ? Number(match[1]) : 0;
  };
  const artworkUrl = (metadata) => {
    const list = metadata && Array.isArray(metadata.artwork) ? metadata.artwork : [];
    const valid = list.filter((item) => item && typeof item.src === "string" && /^https?:\/\//i.test(item.src));
    if (!valid.length) return null;
    const sized = valid
      .map((item) => ({ src: item.src, size: parseSize(item.sizes) }))
      .filter((item) => item.size >= 64)
      .sort((a, b) => a.size - b.size);
    return (sized[0] || valid[0]).src;
  };
  const track = () => {
    const metadata = navigator.mediaSession.metadata;
    const duration = Number.isFinite(current.duration) && current.duration > 0 ? Math.floor(current.duration) : null;
    return {
      kind: "media",
      title: (metadata && metadata.title) || document.title,
      artist: (metadata && metadata.artist) || "",
      state: current.paused ? "paused" : "playing",
      position: seconds(current.currentTime),
      duration,
      artwork: artworkUrl(metadata),
    };
  };
  const report = () => {
    queued = false;
    if (!current) return;
    const message = track();
    const json = JSON.stringify(message);
    if (json === sent) return;
    sent = json;
    lastProgress = Date.now();
    send(message);
  };
  const queue = () => {
    if (queued) return;
    queued = true;
    setTimeout(report, BATCH_MS);
  };
  const onTimeUpdate = () => {
    if (Date.now() - lastProgress >= PROGRESS_MS) queue();
  };
  const adopt = (element) => {
    current = element;
    if (!watched.has(element)) {
      watched.add(element);
      WATCHED_EVENTS.forEach((name) => element.addEventListener(name, queue));
      element.addEventListener("timeupdate", onTimeUpdate);
    }
    queue();
  };

  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function (...args) {
    adopt(this);
    return play.apply(this, args);
  };
  document.addEventListener("play", (event) => adopt(event.target), true);

  const session = MediaSession.prototype;
  const setActionHandler = session.setActionHandler;
  session.setActionHandler = function (action, handler) {
    handlers.set(action, handler);
    return setActionHandler.call(this, action, handler);
  };
  const metadata = Object.getOwnPropertyDescriptor(session, "metadata");
  Object.defineProperty(session, "metadata", {
    ...metadata,
    set(value) {
      metadata.set.call(this, value);
      queue();
    },
  });

  const run = (action) => {
    const handler = handlers.get(action);
    if (handler) handler({ action });
    return Boolean(handler);
  };
  const press = (selector) => {
    const button = document.querySelector(selector);
    if (button) button.click();
    return Boolean(button);
  };
  const restart = () => {
    if (current) current.currentTime = 0;
  };
  const toggle = () => {
    if (!current) return;
    const action = current.paused ? "play" : "pause";
    if (!run(action)) current[action]();
  };
  const next = () => run("nexttrack") || press(".ytp-next-button");
  const previous = () => run("previoustrack") || press(".ytp-prev-button") || restart();
  const seek = (position) => {
    if (!current || !Number.isFinite(position)) return;
    const max = Number.isFinite(current.duration) && current.duration > 0 ? current.duration : position;
    const target = Math.max(0, Math.min(position, max));
    const handler = handlers.get("seekto");
    if (handler) handler({ action: "seekto", seekTime: target });
    else current.currentTime = target;
    queue();
  };
  const controls = { toggle, next, previous };

  window.chrome.webview.addEventListener("message", (event) => {
    if (!event.data) return;
    if (event.data.control === "seek") {
      seek(event.data.position);
      return;
    }
    const control = controls[event.data.control];
    if (control) control();
  });
}
