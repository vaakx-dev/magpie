function preventInnerHTML(selector = "", pattern = "") {
  const matches = negatableMatcher(pattern);
  const descriptor = Object.getOwnPropertyDescriptor(Element.prototype, "innerHTML");
  Object.defineProperty(Element.prototype, "innerHTML", {
    ...descriptor,
    set(html) {
      const targeted = selector === "" || this.matches(selector);
      if (targeted && matches(String(html))) return;
      descriptor.set.call(this, html);
    },
  });
}
