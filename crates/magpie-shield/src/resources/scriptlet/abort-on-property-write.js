function abortOnPropertyWrite(chain) {
  const abort = aborter();
  trapChain(chain, (object, key) => {
    const value = object[key];
    Object.defineProperty(object, key, { configurable: true, get: () => value, set: abort });
  });
}
