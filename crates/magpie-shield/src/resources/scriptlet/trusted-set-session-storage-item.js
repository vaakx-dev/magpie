function trustedSetSessionStorageItem(key, value) {
  writeStorage("sessionStorage", key, dynamicValue(value));
}
