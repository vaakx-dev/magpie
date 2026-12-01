function setLocalStorageItem(key, value) {
  writeStorage("localStorage", key, safeStorageValue(value));
}
