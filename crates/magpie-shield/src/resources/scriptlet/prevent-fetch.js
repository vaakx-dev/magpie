function noFetchIf(propsToMatch, responseBody = "") {
  const BODIES = { "": "", emptyStr: "", emptyObj: "{}", emptyArr: "[]" };
  if (!Object.hasOwn(BODIES, responseBody)) return;
  preventFetch(propsToMatch, BODIES[responseBody]);
}
