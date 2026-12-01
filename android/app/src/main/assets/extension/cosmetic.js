(() => {
  const hide = hider(({ classes, ids }) => {
    browser.runtime.sendMessage({ kind: "cosmetic:names", classes, ids }).catch(() => {});
  });

  browser.runtime
    .sendMessage({ kind: "cosmetic:init" })
    .then((page) => page && hide.learn(page))
    .catch(() => {});
})();
