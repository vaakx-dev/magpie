function defineConstant(chain, value) {
  trapChain(chain, (object, key) => {
    Object.defineProperty(object, key, { configurable: true, get: () => value, set() {} });
  });
}
