function writeStorage(storageName, key, value) {
  const storage = window[storageName];
  if (value === "$remove$") return storage.removeItem(key);
  storage.setItem(key, value);
}
