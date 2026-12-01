function jsonTextEditor(edit) {
  return (text) => {
    let value;
    try {
      value = JSON.parse(text);
    } catch {
      return text;
    }
    return JSON.stringify(edit(value));
  };
}
