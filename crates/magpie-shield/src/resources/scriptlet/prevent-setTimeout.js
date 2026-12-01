function noSetTimeoutIf(needle, delay) {
  preventTimer("setTimeout", needle, delay);
}
