function spoofCss(selector, ...pairs) {
  const spoofed = scriptletOptions(pairs);
  const cssName = (key) => key.replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`);
  const spoof = (style) =>
    new Proxy(style, {
      get(target, key) {
        const name = typeof key === "string" ? cssName(key) : "";
        if (Object.hasOwn(spoofed, name)) return spoofed[name];
        if (key === "getPropertyValue") return (property) => spoofed[property] ?? target.getPropertyValue(property);
        const value = Reflect.get(target, key, target);
        return typeof value === "function" ? value.bind(target) : value;
      },
    });
  proxyApply("getComputedStyle", ({ args: [element], call }) =>
    element instanceof Element && element.matches(selector) ? spoof(call()) : call(),
  );
}
