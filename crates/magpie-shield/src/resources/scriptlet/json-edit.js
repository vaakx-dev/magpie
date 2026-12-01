function jsonEdit(query, ...extra) {
  editJsonParse(jsonEditor(query), scriptletOptions(extra).matches);
}
