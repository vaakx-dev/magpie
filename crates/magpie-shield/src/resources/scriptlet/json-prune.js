function jsonPrune(rawPaths, rawNeedles) {
  const prune = jsonPruner(rawPaths, rawNeedles);
  proxyApply("JSON.parse", ({ call }) => prune(call()));
  proxyApply("Response.prototype.json", ({ call }) => call().then(prune));
}
