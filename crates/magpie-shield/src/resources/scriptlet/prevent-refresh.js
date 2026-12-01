function preventRefresh(delaySecs) {
  const HALFWAY = 500;
  whenReady(() => {
    const meta = document.querySelector('meta[http-equiv="refresh" i][content]');
    if (!meta) return;
    const secs = Math.max(Number.parseFloat(delaySecs || meta.getAttribute("content")) || 0, 0);
    setTimeout(() => window.stop(), secs * HALFWAY);
  });
}
