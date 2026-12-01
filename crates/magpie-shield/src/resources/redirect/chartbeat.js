(() => {
  const noop = () => {};
  window.pSUPERFLY = { activity: noop, virtualPage: noop };
  document.querySelectorAll("style[id^=chartbeat-flicker-control]").forEach((style) => style.remove());
})();
