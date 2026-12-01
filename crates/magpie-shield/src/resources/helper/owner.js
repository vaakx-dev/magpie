function owner(chain, root = window) {
  const keys = chain.split(".");
  const key = keys.pop();
  const object = keys.reduce((parent, name) => parent?.[name], root);
  return { object, key };
}
