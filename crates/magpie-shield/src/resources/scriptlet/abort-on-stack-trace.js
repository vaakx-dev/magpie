function abortOnStackTrace(chain, needle) {
  const abort = aborter();
  const matchesStack = matcher(needle);
  const page = location.href.split("#")[0];
  const STACK_LINE = /^\s*at\s+(?:.*?\()?(.*?)(?::\d+:\d+)?\)?$|^(?:.*@)?(.*?)(?::\d+:\d+)?$/;
  const label = (line) => {
    const [, chromium, firefox] = STACK_LINE.exec(line) ?? [];
    const source = chromium ?? firefox ?? "";
    if (source.split("#")[0] === page) return `inlineScript ${line}`;
    if (source === "" || source === "<anonymous>") return `injectedScript ${line}`;
    return line;
  };
  const inspect = () => {
    const stack = new Error().stack.split("\n").slice(3).map(label).join("\n");
    if (matchesStack(stack)) abort();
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
