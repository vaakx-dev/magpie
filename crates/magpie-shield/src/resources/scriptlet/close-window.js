function closeWindow(pattern) {
  if (matcher(pattern)(location.pathname + location.search)) window.close();
}
