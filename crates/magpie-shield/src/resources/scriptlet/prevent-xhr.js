function noXhrIf(propsToMatch, responseBody = "") {
  const BODIES = { "": "", emptyStr: "", emptyObj: "{}", emptyArr: "[]" };
  if (!Object.hasOwn(BODIES, responseBody)) return;
  preventXhr(propsToMatch, BODIES[responseBody]);
}
