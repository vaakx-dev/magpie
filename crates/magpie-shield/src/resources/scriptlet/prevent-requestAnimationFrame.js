function noRequestAnimationFrameIf(needle) {
  preventTimer("requestAnimationFrame", needle);
}
