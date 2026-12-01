function trustedCreateHtml(selector, html, durationMs) {
  whenReady(() => {
    const parent = document.querySelector(selector);
    if (!parent) return;
    const template = document.createElement("template");
    template.innerHTML = html;
    const nodes = [...template.content.childNodes];
    parent.append(...nodes);
    const lifetimeMs = Number(durationMs);
    if (lifetimeMs > 0) setTimeout(() => nodes.forEach((node) => node.remove()), lifetimeMs);
  });
}
