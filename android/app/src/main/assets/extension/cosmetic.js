(() => {
  const hide = hider(({ classes, ids }) => {
    browser.runtime.sendMessage({ kind: "cosmetic:names", classes, ids }).catch(() => {});
  });

  const learn = () =>
    browser.runtime
      .sendMessage({ kind: "cosmetic:init" })
      .then((page) => {
        if (!page) return;
        hide.learn(page);
        page.blocked.forEach(hide.collapse);
      })
      .catch(() => {});

  browser.runtime.onMessage.addListener((message) => {
    if (message.kind === "cosmetic:collapse") hide.collapse(message.url);
    if (message.kind === "cosmetic:refresh") learn();
  });

  learn();
})();
