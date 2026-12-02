function preventXhr(propsToMatch, body) {
  const DONE = 4;
  const matches = requestMatcher(propsToMatch);
  const blocked = new WeakSet();
  proxyApply("XMLHttpRequest.prototype.open", ({ args: [method, url], self, call }) => {
    if (matches({ method: String(method), url: String(url) })) blocked.add(self);
    return call();
  });
  proxyApply("XMLHttpRequest.prototype.send", ({ self, call }) => {
    if (!blocked.has(self)) return call();
    const settle = () => {
      Object.defineProperties(self, {
        readyState: { value: DONE, configurable: true },
        status: { value: 200, configurable: true },
        statusText: { value: "OK", configurable: true },
        responseText: { value: body, configurable: true },
        response: { value: self.responseType === "json" ? nativeJson().parse(body || "null") : body, configurable: true },
      });
      ["readystatechange", "load", "loadend"].forEach((type) => self.dispatchEvent(new Event(type)));
    };
    setTimeout(settle, 1);
  });
}
