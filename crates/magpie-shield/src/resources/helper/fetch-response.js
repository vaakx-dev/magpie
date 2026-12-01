function editFetchResponse(matches, edit) {
  const native = window.fetch;
  window.fetch = new Proxy(native, {
    apply(method, self, args) {
      const pending = Reflect.apply(method, self, args);
      if (!matches(fetchDetails(...args))) return pending;
      return pending.then(async (response) => {
        const edited = new Response(edit(await response.clone().text()), {
          status: response.status,
          statusText: response.statusText,
          headers: response.headers,
        });
        return Object.defineProperties(edited, {
          url: { value: response.url },
          type: { value: response.type },
          redirected: { value: response.redirected },
        });
      });
    },
  });
}
