function jsonEditor(query) {
  const path = jsonPath(query);
  return path.assigns ? (value) => value : path.edit;
}
