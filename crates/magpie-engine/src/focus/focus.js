(sheets, apply) => {
  if (Object.hasOwn(window, apply)) return window[apply](sheets);

  const host = location.hostname;
  const covers = (domain) => host === domain || host.endsWith(`.${domain}`);
  const css = (next) => next.find(({ domains }) => domains.some(covers))?.css;
  if (css(sheets) === undefined) return;

  const sheet = new CSSStyleSheet();
  const fill = (next) => sheet.replaceSync(css(next) ?? "");
  const markPath = () => {
    const root = document.documentElement;
    if (root && root.dataset.magpiePath !== location.pathname) root.dataset.magpiePath = location.pathname;
  };

  fill(sheets);
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  Object.defineProperty(window, apply, { value: fill });
  markPath();
  new MutationObserver(markPath).observe(document, { childList: true, subtree: true });
  addEventListener("popstate", markPath);
}
