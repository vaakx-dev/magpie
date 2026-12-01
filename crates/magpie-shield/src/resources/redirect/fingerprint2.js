(() => {
  class Fingerprint2 {
    get(callback) {
      if (typeof callback === "function") setTimeout(() => callback("", []), 1);
    }
  }
  Fingerprint2.get = (options, callback) => {
    const fn = typeof options === "function" ? options : callback;
    if (typeof fn === "function") setTimeout(() => fn([]), 1);
  };
  Fingerprint2.getPromise = () => Promise.resolve([]);
  Fingerprint2.x64hash128 = () => "00000000000000000000000000000000";
  window.Fingerprint2 = Fingerprint2;
})();
