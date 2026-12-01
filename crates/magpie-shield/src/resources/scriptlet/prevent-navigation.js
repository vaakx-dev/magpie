function preventNavigation(pattern) {
  const matches = matcher(pattern);
  window.navigation?.addEventListener("navigate", (event) => {
    if (event.cancelable && matches(event.destination.url)) event.preventDefault();
  });
}
