function aborter() {
  const token = `magpie${Math.random().toString(36).slice(2)}`;
  window.addEventListener("error", (event) => {
    if (!String(event.message).includes(token)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
  }, true);
  return () => {
    throw new ReferenceError(token);
  };
}
