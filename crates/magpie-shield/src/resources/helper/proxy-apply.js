function proxyApply(chain, trap) {
  const { object, key } = owner(chain);
  const target = object?.[key];
  if (typeof target !== "function") return;
  object[key] = new Proxy(target, {
    apply: (method, self, args) => trap({ args, self, call: (callArgs = args) => Reflect.apply(method, self, callArgs) }),
  });
}
