function removeClass(tokens, selector) {
  const classes = tokens.split(/\s*\|\s*/).filter(Boolean);
  const query = selector || classes.map((name) => `.${CSS.escape(name)}`).join(",");
  const clean = () => {
    document.querySelectorAll(query).forEach((element) => element.classList.remove(...classes));
  };
  clean();
  new MutationObserver(clean).observe(document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class"],
  });
}
