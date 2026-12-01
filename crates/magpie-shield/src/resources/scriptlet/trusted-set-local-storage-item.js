function trustedSetLocalStorageItem(key, value) {
  writeStorage("localStorage", key, dynamicValue(value));
}
