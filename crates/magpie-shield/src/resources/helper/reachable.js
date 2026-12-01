function reachable(value) {
  return value !== null && (typeof value === "object" || typeof value === "function");
}
