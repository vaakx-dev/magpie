(function (initialGain) {
  const KEY = Symbol.for('magpie.tabVolume');
  const clamp = (value) => {
    const n = Number(value);
    if (!Number.isFinite(n)) return 1;
    return Math.min(1, Math.max(0, n));
  };

  if (globalThis[KEY]) {
    globalThis[KEY].set(initialGain);
    return;
  }

  let currentGain = clamp(initialGain);
  const logicalVolumes = new WeakMap();
  const mediaRefs = new Set();
  const seenMedia = new WeakSet();
  const gainRefs = new Set();
  const contextGains = new WeakMap();
  const origVolumeDesc =
    typeof HTMLMediaElement !== 'undefined'
      ? Object.getOwnPropertyDescriptor(HTMLMediaElement.prototype, 'volume')
      : null;

  const applyMedia = (el) => {
    if (!origVolumeDesc || !origVolumeDesc.set || !origVolumeDesc.get) return;
    try {
      if (!logicalVolumes.has(el)) {
        const raw = origVolumeDesc.get.call(el);
        logicalVolumes.set(el, clamp(raw));
      }
      const logical = logicalVolumes.get(el);
      origVolumeDesc.set.call(el, clamp(logical * currentGain));
    } catch (_) {}
  };

  const trackMedia = (el) => {
    if (!el || typeof HTMLMediaElement === 'undefined' || !(el instanceof HTMLMediaElement)) {
      return;
    }
    if (!seenMedia.has(el)) {
      seenMedia.add(el);
      mediaRefs.add(new WeakRef(el));
    }
    applyMedia(el);
  };

  const scanRoot = (root) => {
    if (!root || typeof root.querySelectorAll !== 'function') return;
    try {
      const list = root.querySelectorAll('audio, video');
      for (let i = 0; i < list.length; i += 1) {
        trackMedia(list[i]);
      }
      const all = root.querySelectorAll('*');
      for (let i = 0; i < all.length; i += 1) {
        if (all[i].shadowRoot) {
          scanRoot(all[i].shadowRoot);
        }
      }
    } catch (_) {}
  };

  // Intercept HTMLMediaElement.prototype.volume so site players never overwrite our multiplier.
  if (origVolumeDesc && origVolumeDesc.configurable && origVolumeDesc.get && origVolumeDesc.set) {
    try {
      Object.defineProperty(HTMLMediaElement.prototype, 'volume', {
        configurable: true,
        enumerable: origVolumeDesc.enumerable,
        get() {
          if (logicalVolumes.has(this)) {
            return logicalVolumes.get(this);
          }
          try {
            return origVolumeDesc.get.call(this);
          } catch (_) {
            return 1;
          }
        },
        set(value) {
          const next = clamp(value);
          logicalVolumes.set(this, next);
          if (!seenMedia.has(this)) {
            seenMedia.add(this);
            mediaRefs.add(new WeakRef(this));
          }
          origVolumeDesc.set.call(this, clamp(next * currentGain));
        },
      });
    } catch (_) {}
  }

  // Track detached new Audio() elements and media started via .play().
  if (typeof HTMLMediaElement !== 'undefined' && typeof HTMLMediaElement.prototype.play === 'function') {
    const origPlay = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function () {
      trackMedia(this);
      return origPlay.apply(this, arguments);
    };
  }

  if (typeof globalThis.Audio === 'function') {
    const OrigAudio = globalThis.Audio;
    const WrappedAudio = function (...args) {
      const el = new OrigAudio(...args);
      trackMedia(el);
      return el;
    };
    WrappedAudio.prototype = OrigAudio.prototype;
    Object.setPrototypeOf(WrappedAudio, OrigAudio);
    try {
      globalThis.Audio = WrappedAudio;
    } catch (_) {}
  }

  // Route Web Audio connections targeting ctx.destination through a per-context master GainNode.
  if (typeof AudioNode !== 'undefined' && typeof AudioNode.prototype.connect === 'function') {
    const origConnect = AudioNode.prototype.connect;
    const ensureMasterGain = (ctx) => {
      if (!ctx || typeof ctx.createGain !== 'function') return null;
      let master = contextGains.get(ctx);
      if (!master) {
        master = ctx.createGain();
        master.gain.value = currentGain;
        origConnect.call(master, ctx.destination);
        contextGains.set(ctx, master);
        gainRefs.add(new WeakRef(master));
      }
      return master;
    };

    AudioNode.prototype.connect = function (destination, ...rest) {
      try {
        const ctx = this.context;
        if (ctx && destination === ctx.destination) {
          const master = ensureMasterGain(ctx);
          if (master && this !== master) {
            return origConnect.call(this, master, ...rest);
          }
        }
      } catch (_) {}
      return origConnect.call(this, destination, ...rest);
    };
  }

  const updateAll = (nextGain) => {
    currentGain = clamp(nextGain);
    for (const ref of mediaRefs) {
      const el = ref.deref();
      if (!el) {
        mediaRefs.delete(ref);
      } else {
        applyMedia(el);
      }
    }
    if (typeof document !== 'undefined') {
      scanRoot(document);
    }
    for (const ref of gainRefs) {
      const node = ref.deref();
      if (!node) {
        gainRefs.delete(ref);
      } else {
        try {
          node.gain.value = currentGain;
        } catch (_) {}
      }
    }
  };

  const observeDocument = () => {
    if (typeof document === 'undefined') return;
    scanRoot(document);
    if (typeof MutationObserver === 'undefined') return;
    const root = document.documentElement || document;
    const observer = new MutationObserver((mutations) => {
      for (let i = 0; i < mutations.length; i += 1) {
        const added = mutations[i].addedNodes;
        for (let j = 0; j < added.length; j += 1) {
          const node = added[j];
          if (node.nodeType !== 1) continue;
          if (node.tagName === 'AUDIO' || node.tagName === 'VIDEO') {
            trackMedia(node);
          } else {
            scanRoot(node);
          }
        }
      }
    });
    observer.observe(root, { childList: true, subtree: true });
  };

  if (typeof document !== 'undefined') {
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', observeDocument, { once: true });
    } else {
      observeDocument();
    }
  }

  Object.defineProperty(globalThis, KEY, {
    value: { set: updateAll },
    configurable: false,
    enumerable: false,
    writable: false,
  });
})
