function abortCurrentScript(chain, needle, context) {
  const abort = aborter();
  const matchesNeedle = matcher(needle);
  const matchesContext = matcher(context);
  const inspect = () => {
    const script = document.currentScript;
    if (!(script instanceof HTMLScriptElement)) return;
    const text = script.textContent || script.src;
    if (matchesNeedle(text) && matchesContext(script.src || text)) abort();
  };
  trapChain(chain, (object, key) => {
    let value = object[key];
    Object.defineProperty(object, key, {
      configurable: true,
      get() {
        inspect();
        return value;
      },
      set(next) {
        inspect();
        value = next;
      },
    });
  });
}
