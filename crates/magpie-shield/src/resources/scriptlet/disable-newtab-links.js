function disableNewtabLinks() {
  document.addEventListener(
    "click",
    (event) => {
      if (!event.target.closest?.("a[target]")) return;
      event.preventDefault();
      event.stopPropagation();
    },
    { capture: true },
  );
}
