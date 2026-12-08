const form = (() => {
  const USERNAME_HINTS = /user|email|login|account|identifier/i;
  const TEXT_TYPES = ["text", "email", "tel", ""];
  const SUBMIT_LABELS = /log ?in|sign ?in|continue|next|submit|create|register|sign ?up/i;

  const visible = (input) =>
    input.getClientRects().length > 0 && input.ownerDocument.defaultView.getComputedStyle(input).visibility !== "hidden";
  const editable = (input) => !input.disabled && !input.readOnly && visible(input);
  const walkInputs = (root, out) => {
    if (!root || !root.querySelectorAll) return;
    for (const element of root.querySelectorAll("*")) {
      if (element instanceof HTMLInputElement && editable(element)) out.push(element);
      if (element.shadowRoot) walkInputs(element.shadowRoot, out);
    }
  };
  const fields = (root) => {
    const out = [];
    walkInputs(root, out);
    return out;
  };
  const closestDeep = (element, selector) => {
    let node = element instanceof Element ? element : null;
    while (node) {
      const match = node.closest(selector);
      if (match) return match;
      const root = node.getRootNode();
      node = root instanceof ShadowRoot ? root.host : null;
    }
    return null;
  };
  const deepActiveElement = (root = document) => {
    let active = root.activeElement;
    while (active && active.shadowRoot && active.shadowRoot.activeElement) {
      active = active.shadowRoot.activeElement;
    }
    return active;
  };
  const targetOf = (event) => {
    const path = event.composedPath ? event.composedPath() : null;
    return path && path.length > 0 ? path[0] : event.target;
  };
  const password = (input) => input.type === "password";
  const textual = (input) => TEXT_TYPES.includes(input.getAttribute("type")?.toLowerCase() ?? "");
  const hinted = (input) =>
    input.autocomplete === "username" ||
    input.type === "email" ||
    USERNAME_HINTS.test(`${input.name} ${input.id} ${input.placeholder} ${input.getAttribute("aria-label") ?? ""}`);
  const scope = (element) => closestDeep(element, "form") ?? element.ownerDocument;
  const hasSubmitter = (root) => {
    if (!root || !root.querySelectorAll) return false;
    for (const element of root.querySelectorAll("button, input, [role=button]")) {
      if (element.type === "submit" || SUBMIT_LABELS.test(element.textContent || element.value || "")) return true;
    }
    for (const element of root.querySelectorAll("*")) {
      if (element.shadowRoot && hasSubmitter(element.shadowRoot)) return true;
    }
    return false;
  };

  const passwords = (root) => fields(root).filter(password);
  const username = (root) => {
    const inputs = fields(root);
    const first = inputs.find(password);
    const before = (input) => !first || Boolean(input.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING);
    const candidates = inputs.filter((input) => textual(input) && before(input));
    return candidates.find(hinted) ?? (first ? candidates.at(-1) : undefined);
  };
  const role = (element) => {
    if (!(element instanceof HTMLInputElement) || !editable(element)) return null;
    if (password(element)) return element.autocomplete === "new-password" ? "new_password" : "password";
    const root = scope(element);
    const signIn =
      passwords(root).length > 0 ||
      element.autocomplete === "username" ||
      (hinted(element) && hasSubmitter(root));
    return signIn && username(root) === element ? "username" : null;
  };
  const submitter = (element) => {
    const control = closestDeep(element, "button, input, [role=button]");
    if (!control) return null;
    const submits = control.type === "submit" || SUBMIT_LABELS.test(control.textContent || control.value || "");
    return submits ? control : null;
  };

  return { fields, passwords, username, role, scope, submitter, deepActiveElement, targetOf };
})();
