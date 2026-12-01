function hrefSanitizer(selector, source) {
  const target = (anchor) =>
    source?.startsWith("?") ? new URL(anchor.href).searchParams.get(source.slice(1)) : anchor.textContent?.trim();
  const sanitize = () => {
    document.querySelectorAll(selector).forEach((anchor) => {
      const url = target(anchor);
      if (anchor instanceof HTMLAnchorElement && url && /^https?:\/\//i.test(url)) anchor.href = url;
    });
  };
  sanitize();
  new MutationObserver(sanitize).observe(document, { childList: true, subtree: true });
}
