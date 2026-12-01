function fetchDetails(input, init = {}) {
  const request = input instanceof Request ? input : null;
  return {
    url: String(request?.url ?? input),
    method: String(init.method ?? request?.method ?? "GET"),
    body: init.body ?? "",
    mode: init.mode ?? request?.mode ?? "",
    credentials: init.credentials ?? request?.credentials ?? "",
  };
}
