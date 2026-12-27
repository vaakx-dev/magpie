(() => {
  const bridge = window.chrome?.webview;
  if (!bridge) return;
  let pageKnown = false;
  const sheets = new Set();

  const appendCss = (css) => {
    if (!css) return;
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    sheets.add(sheet);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  };

  const hide = hider(({ classes, ids }) => bridge.postMessage({ kind: "names", classes, ids }));

  const learnPage = (page) => {
    pageKnown = true;
    if (sheets.size) {
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((sheet) => !sheets.has(sheet));
      sheets.clear();
    }
    appendCss(page.css);
    hide.learn(page);
  };

  bridge.addEventListener("message", ({ data }) => {
    if (data?.kind === "cosmetic:css") appendCss(data.css);
    if (data?.kind === "cosmetic:page") learnPage(data);
    if (data?.kind === "cosmetic:collapse") hide.collapse(data.url);
  });

  Object.defineProperty(window, Symbol.for("magpie.cosmeticPage"), { value: learnPage });

  setTimeout(() => {
    if (!pageKnown) bridge.postMessage({ kind: "page" });
  });
})();
