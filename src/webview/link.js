(send) => {
  if (!send) return;
  const MIDDLE = 1;
  const PRIMARY = 0;

  const modified = event => !event.altKey && !event.metaKey && (event.button === MIDDLE || (event.button === PRIMARY && event.ctrlKey !== event.shiftKey));
  const link = (event) => {
    const target = event.target instanceof Element ? event.target.closest("a[href], area[href]") : null;
    const web = target && (target.protocol === "http:" || target.protocol === "https:");
    return web ? target : null;
  };
  const open = (event) => {
    if (!event.isTrusted || event.defaultPrevented || !modified(event)) return;
    const target = link(event);
    if (!target || target.hasAttribute("download")) return;
    event.preventDefault();
    send({ kind: "link", url: target.href, shift:event.shiftKey, middle:event.button === MIDDLE });
  };

  window.addEventListener("click", open);
  window.addEventListener("auxclick", open);
}
