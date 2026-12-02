function jsonTextEditor(edit) {
  const { parse, stringify } = nativeJson();
  return (text) => {
    let value;
    try {
      value = parse(text);
    } catch {
      return text;
    }
    return stringify(edit(value));
  };
}
