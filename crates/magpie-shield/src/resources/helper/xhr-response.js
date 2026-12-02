function editXhrResponse(matches, edit) {
  const DONE = 4;
  const requests = new WeakMap();
  const { parse, stringify } = nativeJson();
  const prototype = XMLHttpRequest.prototype;
  const open = prototype.open;
  prototype.open = function (method, url, ...rest) {
    requests.set(this, { matched: matches({ method: String(method), url: String(url) }) });
    return open.call(this, method, url, ...rest);
  };
  const editedText = (request, text) => {
    const state = requests.get(request);
    if (state.text === undefined) state.text = edit(text);
    return state.text;
  };
  const editedResponse = (request, response) => {
    if (typeof response === "string") return editedText(request, response);
    if (request.responseType !== "json") return response;
    return parse(editedText(request, stringify(response)));
  };
  const intercept = (property, transform) => {
    const descriptor = Object.getOwnPropertyDescriptor(prototype, property);
    Object.defineProperty(prototype, property, {
      ...descriptor,
      get() {
        const value = descriptor.get.call(this);
        if (!requests.get(this)?.matched || this.readyState !== DONE) return value;
        return transform(this, value);
      },
    });
  };
  intercept("responseText", editedText);
  intercept("response", editedResponse);
}
