function trustedPreventDomBypass(method, property) {
  const frames = (node) => {
    if (node instanceof HTMLIFrameElement) return [node];
    return node instanceof Element ? [...node.querySelectorAll("iframe")] : [];
  };
  const { object: source, key } = owner(property);
  const shield = (frame) => {
    const view = frame.contentWindow;
    if (!view) return;
    const { object: target } = owner(property, view);
    if (!reachable(target)) return;
    Object.defineProperty(target, key, { configurable: true, writable: true, value: source[key] });
  };
  proxyApply(method, ({ args, call }) => {
    const result = call();
    args.flatMap(frames).forEach(shield);
    return result;
  });
}
