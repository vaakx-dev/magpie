(send) => (receive) => {
  window.chrome.webview.addEventListener("message", (event) => receive(event.data));
  return send;
}
