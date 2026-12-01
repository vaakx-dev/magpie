function multiup() {
  document.addEventListener(
    "click",
    (event) => {
      const button = event.target.closest?.("button[link]");
      const link = button?.getAttribute("link")?.trim();
      if (!link || button.parentElement?.localName !== "form") return;
      event.preventDefault();
      event.stopPropagation();
      location.href = link;
    },
    { capture: true },
  );
}
