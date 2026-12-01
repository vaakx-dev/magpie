(() => {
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
})();
