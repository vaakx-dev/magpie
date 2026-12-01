function whenReady(run) {
  if (document.readyState !== "loading") return run();
  document.addEventListener("DOMContentLoaded", run, { once: true });
}
