(() => {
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
})();
