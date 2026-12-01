function trustedClickElement(selectors, extraMatch = "", delayMs = "") {
  const WAIT_LIMIT_MS = 10000;
  const present = (token) => {
    const [, store, name] = /^(cookie|localStorage):(.+)$/.exec(token) ?? [];
    if (store === "cookie") return document.cookie.split(/;\s*/).some((entry) => entry.split("=")[0] === name);
    return store === "localStorage" && window.localStorage.getItem(name) !== null;
  };
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const element = (selector) =>
    new Promise((resolve) => {
      const find = () => {
        const found = document.querySelector(selector);
        if (!found) return;
        observer.disconnect();
        resolve(found);
      };
      const observer = new MutationObserver(find);
      observer.observe(document, { childList: true, subtree: true });
      setTimeout(() => {
        observer.disconnect();
        resolve(null);
      }, WAIT_LIMIT_MS);
      find();
    });
  const click = async (selector) => {
    const target = await element(selector);
    target?.click();
    return Boolean(target);
  };
  const perform = (step) => (/^\d+$/.test(step) ? sleep(Number(step)).then(() => true) : click(step));
  const run = async (steps) => {
    await sleep(Number(delayMs) || 0);
    for (const step of steps) {
      if (!(await perform(step))) return;
    }
  };
  const conditions = extraMatch.split(/\s*,\s*/).filter(Boolean);
  if (!conditions.every(present)) return;
  whenReady(() => run(selectors.split(/\s*,\s*/).filter(Boolean)));
}
