function trustedSuppressNativeMethod(method, signature = "", how = "abort", stackNeedle = "") {
  const predicate = (expected) => {
    if (typeof expected === "string") {
      const matches = matcher(expected);
      return (value) => matches(String(value));
    }
    if (!reachable(expected)) return (value) => value === expected;
    const tests = Object.entries(expected).map(([key, nested]) => [key, predicate(nested)]);
    return (value) => reachable(value) && tests.every(([key, test]) => test(value[key]));
  };
  const tests = signature === "" ? [] : signature.split("|").map((part) => predicate(nativeJson().parse(part)));
  const matchesStack = matcher(stackNeedle);
  const suppress = how === "prevent" ? () => undefined : aborter();
  proxyApply(method, ({ args, call }) => {
    const targeted = tests.every((test, index) => test(args[index])) && matchesStack(new Error().stack);
    return targeted ? suppress() : call();
  });
}
