function jsonLinesEditor(edit) {
  const editLine = jsonTextEditor(edit);
  return (text) => text.split("\n").map((line) => (line.trim() === "" ? line : editLine(line))).join("\n");
}
