(() => {
  const AD_BLOCKER_COOKIE_SECS = 30;
  const expires = new Date(Date.now() + AD_BLOCKER_COOKIE_SECS * 1000).toUTCString();
  document.cookie = `__adblocker=false; expires=${expires}; path=/`;
})();
