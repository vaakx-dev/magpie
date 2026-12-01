function setAttributes(selector, attribute, valueFor) {
  const apply = () => {
    document.querySelectorAll(selector).forEach((element) => {
      const value = valueFor(element);
      if (element.getAttribute(attribute) !== value) element.setAttribute(attribute, value);
    });
  };
  apply();
  new MutationObserver(apply).observe(document, { childList: true, subtree: true, attributes: true });
}
