function removeAttr(tokens, selector) {
  const attributes = tokens.split(/\s*\|\s*/).filter(Boolean);
  const query = selector || attributes.map((attribute) => `[${attribute}]`).join(",");
  const clean = () => {
    document.querySelectorAll(query).forEach((element) => {
      attributes.forEach((attribute) => element.removeAttribute(attribute));
    });
  };
  clean();
  new MutationObserver(clean).observe(document, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: attributes,
  });
}
