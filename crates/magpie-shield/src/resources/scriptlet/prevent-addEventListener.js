function addEventListenerDefuser(type, handler) {
  const matchesType = matcher(type);
  const matchesHandler = matcher(handler);
  const handlerText = (listener) => String(typeof listener === "function" ? listener : listener?.handleEvent ?? "");
  proxyApply("EventTarget.prototype.addEventListener", ({ args: [eventType, listener], call }) => {
    if (matchesType(String(eventType)) && matchesHandler(handlerText(listener))) return undefined;
    return call();
  });
}
