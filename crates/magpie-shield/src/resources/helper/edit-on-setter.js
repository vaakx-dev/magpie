function editOnSetter(chain, edit) {
  trapChain(chain, (object, key) => {
    let value = reachable(object[key]) ? edit(object[key]) : object[key];
    Object.defineProperty(object, key, {
      configurable: true,
      get: () => value,
      set(next) {
        value = reachable(next) ? edit(next) : next;
      },
    });
  });
}
