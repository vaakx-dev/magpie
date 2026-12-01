function trustedSetAttr(selector, attribute, value = "") {
  setAttributes(selector, attribute, () => value);
}
