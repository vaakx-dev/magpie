function trustedOverrideElementMethod(method, selector, disposition = "") {
  const abort = aborter();
  const outcome = () => {
    if (disposition === "throw") return abort();
    return disposition === "" ? undefined : trustedConstant(disposition);
  };
  proxyApply(method, ({ self, call }) => (self instanceof Element && self.matches(selector) ? outcome() : call()));
}
