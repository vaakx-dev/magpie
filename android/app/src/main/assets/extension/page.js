(() => {
  const NATIVE_APP = "magpie";
  const DARKEN = "invert(1) hue-rotate(180deg) contrast(0.8)";
  const RESTORE = "contrast(1.25) hue-rotate(180deg) invert(1)";
  const KEPT = "img, picture, video, canvas, iframe, embed, object, svg image, [style*='background-image'], magpie-reader";
  const ACTIVE = ":root:not(:has(:fullscreen))";
  const DARK_LIMIT = 0.5;
  const BLANK_CANVAS = { red: 255, green: 255, blue: 255 };
  const READER = "magpie-reader";
  const MIN_PARAGRAPH = 25;
  const ANCESTOR_WEIGHTS = [1, 0.5, 0.25];
  const SEMANTIC = "article, main, [role='main'], [itemprop='articleBody']";
  const SEMANTIC_BONUS = 1.25;
  const PARAGRAPHS = "p, pre, blockquote, li, h2, h3, td";
  const CLUTTER = [
    "script", "style", "noscript", "template", "link", "meta", "iframe", "embed", "object", "form", "button",
    "input", "select", "textarea", "nav", "footer", "aside", "dialog", "svg", "canvas",
    "[role='navigation']", "[role='banner']", "[role='complementary']", "[role='dialog']", "[aria-hidden='true']", "[hidden]",
    "[class*='advert' i]", "[class*='sponsor' i]", "[class*='share' i]", "[class*='social' i]", "[class*='related' i]",
    "[class*='newsletter' i]", "[class*='comment' i]", "[class*='promo' i]", "[class*='cookie' i]", "[class*='popup' i]",
  ].join(", ");
  const ICON_LINKS = "link[rel~='icon' i], link[rel~='apple-touch-icon' i]";
  const WEB_ICON = /^https?:/;
  const VECTOR_ICON = /\.svg($|[?#])/i;
  const TOUCH_ICON_SIZE = 180;
  const USERNAME_HINTS = /user|email|login|account|identifier/i;
  const TEXT_TYPES = ["text", "email", "tel", ""];
  const KEPT_ATTRIBUTES = new Set(["href", "src", "srcset", "sizes", "alt", "title", "colspan", "rowspan", "datetime", "controls", "poster"]);
  const READER_FONTS = {
    serif: "Charter, Georgia, serif",
    sans: "system-ui, -apple-system, sans-serif",
    mono: "ui-monospace, SFMono-Regular, Menlo, monospace",
  };
  const READER_FONT_ORDER = ["serif", "sans", "mono"];
  const READER_FONT_LABELS = { serif: "Serif", sans: "Sans", mono: "Mono" };
  const READER_SIZE_MIN = 14;
  const READER_SIZE_MAX = 28;
  const READER_SIZE_STEP = 2;
  const PENDING_USER_KEY = "__magpie_pending_user";
  const PENDING_USER_TTL_MS = 5 * 60 * 1000;
  const READER_STYLE = `
    :host { all: initial; position: fixed !important; inset: 0 !important; z-index: 2147483647 !important; display: block !important; }
    .reader {
      --page: #ffffff; --text: #1f1f1f; --muted: #5c5c5c; --raised: #f2f2f2;
      --reader-font: Charter, Georgia, serif; --reader-size: 18px;
      position: absolute; inset: 0; overflow-y: auto; background: var(--page); color: var(--text);
      font-family: var(--reader-font); font-size: var(--reader-size); line-height: 1.7;
    }
    @media (prefers-color-scheme: dark) {
      .reader { --page: #1c1c1c; --text: #ececec; --muted: #a3a3a3; --raised: #303030; }
    }
    .bar { position: sticky; top: 0; display: flex; align-items: center; gap: 6px; padding: 10px 16px; background: var(--page); box-shadow: 0 1px 8px rgb(0 0 0 / 0.08); font: 14px/1 system-ui, sans-serif; }
    .site { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--muted); }
    button { font: inherit; color: var(--text); background: var(--raised); border: 0; border-radius: 8px; padding: 8px 10px; }
    article { max-width: 680px; margin: 0 auto; padding: 24px 20px 96px; overflow-wrap: break-word; }
    h1 { font-size: 1.6em; line-height: 1.25; margin: 0 0 0.8em; }
    a { color: inherit; }
    img, video, picture { max-width: 100%; height: auto; border-radius: 6px; }
    blockquote { margin-inline: 0; padding-left: 1em; color: var(--muted); }
    pre { overflow-x: auto; padding: 12px; background: var(--raised); border-radius: 8px; }
  `;

  const dark = document.createElement("style");
  dark.media = "not all";
  dark.textContent = `
    ${ACTIVE} { filter: ${DARKEN} !important; }
    ${ACTIVE} :is(${KEPT}) { filter: ${RESTORE} !important; }
    ${ACTIVE} :is(${KEPT}) :is(${KEPT}) { filter: none !important; }
  `;
  document.documentElement.append(dark);
  const painter = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });

  let forceDark = false;
  let pageDark = false;
  let backgroundPlay = false;
  let readerFont = "serif";
  let readerSize = 18;
  let activeReader = null;
  let activeFontButton = null;

  const keepVisible = (property, visible) => {
    Object.defineProperty(window.wrappedJSObject.Document.prototype, property, {
      configurable: true,
      enumerable: true,
      get: exportFunction(() => (backgroundPlay ? visible : document[property]), window),
    });
  };
  keepVisible("hidden", false);
  keepVisible("visibilityState", "visible");
  window.addEventListener(
    "visibilitychange",
    (event) => {
      if (backgroundPlay) event.stopImmediatePropagation();
    },
    true,
  );

  const rgba = (color) => {
    painter.clearRect(0, 0, 1, 1);
    painter.fillStyle = color;
    painter.fillRect(0, 0, 1, 1);
    const [red, green, blue, alpha] = painter.getImageData(0, 0, 1, 1).data;
    return { red, green, blue, alpha };
  };

  const brightness = ({ red, green, blue }) => (0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255;

  const backdrop = () =>
    [document.body, document.documentElement]
      .map((element) => rgba(getComputedStyle(element).backgroundColor))
      .find(({ alpha }) => alpha > 0);

  const darkScheme = () => {
    const scheme = getComputedStyle(document.documentElement).colorScheme;
    const prefersDark = matchMedia("(prefers-color-scheme: dark)").matches;
    return scheme.includes("dark") && (!scheme.includes("light") || prefersDark);
  };

  const lightText = () => brightness(rgba(getComputedStyle(document.body).color)) > DARK_LIMIT;

  const alreadyDark = (color) => (color ? brightness(color) < DARK_LIMIT : darkScheme() || lightText());

  const paintCanvas = ({ red, green, blue }) => {
    dark.sheet.cssRules[0].style.setProperty("background-color", `rgb(${red} ${green} ${blue})`, "important");
  };

  const renderDark = () => {
    dark.media = forceDark && !pageDark ? "all" : "not all";
  };

  const measure = () => {
    dark.media = "not all";
    const color = backdrop();
    pageDark = alreadyDark(color);
    paintCanvas(color ?? BLANK_CANVAS);
    renderDark();
  };

  const measureOnceBodied = () => {
    if (document.body) return measure();
    if (document.readyState === "loading") requestAnimationFrame(measureOnceBodied);
  };

  const scores = () => {
    const tally = new Map();
    for (const paragraph of document.body.querySelectorAll(PARAGRAPHS)) {
      const length = paragraph.textContent.trim().length;
      if (length < MIN_PARAGRAPH) continue;
      let ancestor = paragraph.parentElement;
      for (const weight of ANCESTOR_WEIGHTS) {
        if (!ancestor || ancestor === document.documentElement) break;
        tally.set(ancestor, (tally.get(ancestor) ?? 0) + length * weight);
        ancestor = ancestor.parentElement;
      }
    }
    return tally;
  };

  const mainContent = () =>
    [...scores()]
      .map(([element, score]) => [element, element.matches(SEMANTIC) ? score * SEMANTIC_BONUS : score])
      .reduce((best, entry) => (entry[1] > best[1] ? entry : best), [document.body, 0])[0];

  const tidy = (root) => {
    root.querySelectorAll(CLUTTER).forEach((element) => element.remove());
    for (const element of root.querySelectorAll("*")) {
      [...element.attributes].filter(({ name }) => !KEPT_ATTRIBUTES.has(name)).forEach(({ name }) => element.removeAttribute(name));
    }
    return root;
  };

  const applyReaderStyle = () => {
    if (!activeReader) return;
    activeReader.style.setProperty("--reader-font", READER_FONTS[readerFont] ?? READER_FONTS.serif);
    activeReader.style.setProperty("--reader-size", `${readerSize}px`);
    if (activeFontButton) activeFontButton.textContent = READER_FONT_LABELS[readerFont] ?? "Serif";
  };

  const setReaderStyle = (font, size) => {
    if (font && READER_FONTS[font]) readerFont = font;
    if (typeof size === "number" && Number.isFinite(size)) {
      readerSize = Math.min(READER_SIZE_MAX, Math.max(READER_SIZE_MIN, Math.round(size)));
    }
    applyReaderStyle();
  };

  const openReader = () => {
    const host = document.createElement(READER);
    const shadow = host.attachShadow({ mode: "closed" });
    const style = Object.assign(document.createElement("style"), { textContent: READER_STYLE });
    const reader = Object.assign(document.createElement("div"), { className: "reader" });
    const bar = Object.assign(document.createElement("div"), { className: "bar" });
    const site = Object.assign(document.createElement("span"), { className: "site", textContent: location.hostname });
    const smaller = Object.assign(document.createElement("button"), { textContent: "A−" });
    const larger = Object.assign(document.createElement("button"), { textContent: "A+" });
    const fontBtn = Object.assign(document.createElement("button"), { textContent: READER_FONT_LABELS[readerFont] ?? "Serif" });
    const exit = Object.assign(document.createElement("button"), { textContent: "Close" });
    const article = document.createElement("article");
    const heading = Object.assign(document.createElement("h1"), { textContent: document.title });
    article.append(heading, tidy(mainContent().cloneNode(true)));
    smaller.addEventListener("click", () => setReaderStyle(null, readerSize - READER_SIZE_STEP));
    larger.addEventListener("click", () => setReaderStyle(null, readerSize + READER_SIZE_STEP));
    fontBtn.addEventListener("click", () => {
      const next = READER_FONT_ORDER[(READER_FONT_ORDER.indexOf(readerFont) + 1) % READER_FONT_ORDER.length];
      setReaderStyle(next, null);
    });
    exit.addEventListener("click", () => {
      activeReader = null;
      activeFontButton = null;
      host.remove();
    });
    activeReader = reader;
    activeFontButton = fontBtn;
    applyReaderStyle();
    bar.append(site, smaller, larger, fontBtn, exit);
    reader.append(bar, article);
    shadow.append(style, reader);
    document.documentElement.append(host);
  };

  const toggleReader = () => {
    const open = document.querySelector(READER);
    if (open) {
      activeReader = null;
      activeFontButton = null;
      open.remove();
    } else {
      openReader();
    }
  };

  const visible = (input) => input.getClientRects().length > 0 && getComputedStyle(input).visibility !== "hidden";
  const editable = (input) => !input.disabled && !input.readOnly && visible(input);

  const collectInputs = (root, found = []) => {
    if (!root || typeof root.querySelectorAll !== "function") return found;
    for (const element of root.querySelectorAll("*")) {
      if (element instanceof HTMLInputElement && editable(element)) found.push(element);
      if (element.shadowRoot) collectInputs(element.shadowRoot, found);
    }
    return found;
  };

  const deepActiveElement = () => {
    let active = document.activeElement;
    while (active && active.shadowRoot && active.shadowRoot.activeElement) {
      active = active.shadowRoot.activeElement;
    }
    return active;
  };

  const eventTarget = (event) => {
    const path = typeof event.composedPath === "function" ? event.composedPath() : null;
    return path && path.length > 0 ? path[0] : event.target;
  };

  const fields = (root) => collectInputs(root);
  const secret = (input) => input.type === "password";
  const passwords = (root) => fields(root).filter(secret);
  const textual = (input) => TEXT_TYPES.includes(input.getAttribute("type")?.toLowerCase() ?? "");
  const hinted = (input) =>
    input.autocomplete === "username" ||
    input.type === "email" ||
    USERNAME_HINTS.test(`${input.name} ${input.id} ${input.placeholder} ${input.getAttribute("aria-label") ?? ""}`);
  const formOf = (element) => (element instanceof Element ? element.closest("form") ?? document : document);

  const usernameIn = (root) => {
    const inputs = fields(root);
    const first = inputs.find(secret);
    const before = (input) => !first || input.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING;
    const candidates = inputs.filter((input) => textual(input) && before(input));
    return candidates.find(hinted) ?? (first ? candidates.at(-1) : undefined);
  };

  const loginField = (element) => {
    if (!(element instanceof HTMLInputElement) || !editable(element)) return false;
    if (secret(element)) return true;
    const root = formOf(element);
    if (passwords(root).length > 0 && usernameIn(root) === element) return true;
    return textual(element) && hinted(element);
  };

  const loginForm = () => {
    const focused = deepActiveElement();
    if (loginField(focused)) return formOf(focused);
    const firstPassword = passwords(document)[0];
    if (firstPassword) return formOf(firstPassword);
    const firstUsername = usernameIn(document);
    if (firstUsername) return formOf(firstUsername);
    return document;
  };

  const readPendingUsername = () => {
    try {
      const raw = sessionStorage.getItem(PENDING_USER_KEY);
      if (!raw) return "";
      const parsed = JSON.parse(raw);
      if (!parsed || parsed.origin !== location.origin) return "";
      if (Date.now() - parsed.time > PENDING_USER_TTL_MS) {
        sessionStorage.removeItem(PENDING_USER_KEY);
        return "";
      }
      return typeof parsed.username === "string" ? parsed.username : "";
    } catch {
      return "";
    }
  };

  const writePendingUsername = (username) => {
    const clean = (username ?? "").trim();
    if (!clean) return;
    try {
      sessionStorage.setItem(PENDING_USER_KEY, JSON.stringify({ origin: location.origin, username: clean, time: Date.now() }));
    } catch {
      return;
    }
  };

  const clearPendingUsername = () => {
    try {
      sessionStorage.removeItem(PENDING_USER_KEY);
    } catch {
      return;
    }
  };

  const type = (input, value) => {
    input.focus();
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
    if (setter) setter.call(input, value);
    else input.value = value;
    input.dispatchEvent(new Event("input", { bubbles: true, composed: true }));
    input.dispatchEvent(new Event("change", { bubbles: true, composed: true }));
  };

  const samePage = (page) => new URL(page).origin === location.origin;

  const fillLogin = ({ page, username, password }) => {
    if (!samePage(page)) return;
    const root = loginForm();
    const usernameInput = usernameIn(root);
    const passwordInput = passwords(root)[0];
    if (usernameInput && username) {
      type(usernameInput, username);
      writePendingUsername(username);
    }
    if (passwordInput && password) type(passwordInput, password);
  };

  const fillNewPassword = ({ page, password }) => {
    if (!samePage(page)) return;
    passwords(loginForm()).forEach((input) => type(input, password));
  };

  const hidden = new CSSStyleSheet();
  let picker;

  const selectorFor = (target) => {
    const path = [];
    for (let node = target; node; node = node.parentElement) {
      if (node === document.body) return path.length ? ["body", ...path].join(">") : null;
      if (node === document.documentElement) return null;
      if (/^[a-zA-Z_][a-zA-Z0-9_-]{0,127}$/.test(node.id) && document.querySelectorAll("#" + node.id).length === 1) {
        return ["#" + node.id, ...path].join(">");
      }
      let index = 1;
      for (let sibling = node.previousElementSibling; sibling; sibling = sibling.previousElementSibling) {
        if (sibling.localName === node.localName) index++;
      }
      path.unshift(node.localName + ":nth-of-type(" + index + ")");
    }
    return null;
  };

  const pick = (event) => {
    if (!event.isTrusted || !picker) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const target = document.elementsFromPoint(event.clientX, event.clientY).find((node) => node !== picker);
    const selector = selectorFor(target);
    if (selector) port.postMessage({ kind: "hide", selector });
  };

  const selectItems = (enabled) => {
    if (!enabled) {
      picker?.remove();
      picker = null;
      removeEventListener("click", pick, true);
      return;
    }
    if (picker) return;
    picker = document.createElement("magpie-picker");
    picker.style.cssText = "all:initial!important;position:fixed!important;inset:0!important;z-index:2147483647!important;cursor:crosshair!important";
    document.documentElement.append(picker);
    addEventListener("click", pick, true);
  };

  const cosmeticSheet = new CSSStyleSheet();
  let cosmeticRules = {};

  const applyCosmetics = (categories) => {
    cosmeticRules = Object.fromEntries(Object.entries(protection).filter(([name]) => categories.includes(name)));
    const selectors = Object.values(cosmeticRules).join(",");
    cosmeticSheet.replaceSync(selectors ? selectors + "{display:none!important}" : "");
    if (selectors && !document.adoptedStyleSheets.includes(cosmeticSheet)) document.adoptedStyleSheets.push(cosmeticSheet);
  };

  const reportBreakdown = async (destination) => {
    const counts = await browser.runtime.sendMessage({ kind: "breakdown" });
    if (destination !== port) return;
    const hiddenCounts = Object.entries(cosmeticRules).map(([name, selectors]) => [name, document.querySelectorAll(selectors).length]);
    destination.postMessage({ kind: "breakdown", ...counts, ...Object.fromEntries(hiddenCounts) });
  };

  const receive = (message) => {
    switch (message.kind) {
      case "cosmetics":
        applyCosmetics(message.categories);
        return;
      case "breakdown":
        reportBreakdown(port);
        return;
      case "hidden":
        hidden.replaceSync(message.rules.map((selector) => selector + "{display:none!important}").join("\n"));
        if (message.rules.length && !document.adoptedStyleSheets.includes(hidden)) document.adoptedStyleSheets.push(hidden);
        selectItems(message.selecting);
        return;
      case "page":
        forceDark = message.dark;
        backgroundPlay = message.backgroundPlay;
        setReaderStyle(message.readerFont, message.readerSize);
        renderDark();
        return;
      case "background":
        backgroundPlay = message.enabled;
        return;
      case "dark":
        forceDark = message.enabled;
        renderDark();
        return;
      case "reader":
        toggleReader();
        return;
      case "reader_style":
        setReaderStyle(message.font, message.size);
        return;
      case "fill":
        fillLogin(message);
        return;
      case "new_password":
        fillNewPassword(message);
        return;
    }
  };

  const connect = () => {
    const native = browser.runtime.connectNative(NATIVE_APP);
    native.onMessage.addListener(receive);
    return native;
  };

  let port = connect();
  addEventListener("pagehide", () => {
    selectItems(false);
    port.disconnect();
  });
  addEventListener("pageshow", (event) => {
    if (event.persisted) port = connect();
  });
  const iconSize = (link) => {
    const declared = Array.from(link.sizes, (size) => parseInt(size, 10) || 0);
    const touch = link.rel.toLowerCase().includes("apple-touch-icon") ? TOUCH_ICON_SIZE : 0;
    return Math.max(touch, ...declared);
  };

  const reportIcons = () => {
    const urls = [...document.querySelectorAll(ICON_LINKS)]
      .filter((link) => WEB_ICON.test(link.href) && !VECTOR_ICON.test(link.href) && link.type !== "image/svg+xml")
      .sort((first, second) => iconSize(second) - iconSize(first))
      .map((link) => link.href);
    if (urls.length > 0) port.postMessage({ kind: "icons", page: location.href, urls });
  };

  const reportLoginField = (focused) => (event) => {
    if (loginField(eventTarget(event))) port.postMessage({ kind: "login_field", focused });
  };

  const capturePendingFrom = (root) => {
    const username = usernameIn(root)?.value?.trim();
    if (username) writePendingUsername(username);
  };

  const submittedFrom = (root) => {
    const password = passwords(root).find((input) => input.value)?.value;
    if (!password) {
      capturePendingFrom(root);
      return;
    }
    const username = usernameIn(root)?.value?.trim() || readPendingUsername();
    clearPendingUsername();
    port.postMessage({ kind: "submitted", username, password });
  };

  const submitButton = (element) => (element instanceof Element ? element.closest("button, input[type='submit' i]") : null);

  const reportSubmit = (event) => submittedFrom(formOf(eventTarget(event)));

  const reportSubmitClick = (event) => {
    const target = eventTarget(event);
    if (submitButton(target)) submittedFrom(formOf(target));
  };

  const reportUsernameChange = (event) => {
    const target = eventTarget(event);
    if (target instanceof HTMLInputElement && textual(target) && hinted(target) && target.value.trim()) {
      writePendingUsername(target.value);
    }
  };

  paintCanvas(BLANK_CANVAS);
  addEventListener("focusin", reportLoginField(true), true);
  addEventListener("click", reportLoginField(true), true);
  addEventListener("focusout", reportLoginField(false), true);
  addEventListener("change", reportUsernameChange, true);
  addEventListener("submit", reportSubmit, true);
  addEventListener("click", reportSubmitClick, true);
  requestAnimationFrame(measureOnceBodied);
  document.addEventListener("DOMContentLoaded", measureOnceBodied);
  addEventListener("load", measureOnceBodied);
  document.addEventListener("DOMContentLoaded", reportIcons);
})();
