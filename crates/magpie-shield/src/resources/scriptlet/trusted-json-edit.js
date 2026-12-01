function trustedJsonEdit(query, ...extra) {
  editJsonParse(trustedJsonEditor(query), scriptletOptions(extra).matches);
}
