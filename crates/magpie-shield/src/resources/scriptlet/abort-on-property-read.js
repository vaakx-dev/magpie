function abortOnPropertyRead(chain) {
  const abort = aborter();
  trapChain(chain, (object, key) => {
    Object.defineProperty(object, key, { configurable: true, get: abort, set() {} });
  });
}
