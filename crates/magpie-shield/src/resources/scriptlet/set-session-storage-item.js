function setSessionStorageItem(key, value) {
  writeStorage("sessionStorage", key, safeStorageValue(value));
}
