(send) => {
  if (!send) return;
  const PENDING_KEY = "__magpie_pending_user";
  const PENDING_TTL_MS = 5 * 60 * 1000;
  const state = { field: null, frame: 0 };

  const savePendingUsername = (value) => {
    const trimmed = typeof value === "string" ? value.trim() : "";
    if (!trimmed) return;
    try {
      sessionStorage.setItem(PENDING_KEY, JSON.stringify({ username: trimmed, at: Date.now() }));
    } catch {}
  };
  const takePendingUsername = () => {
    try {
      const raw = sessionStorage.getItem(PENDING_KEY);
      if (!raw) return "";
      sessionStorage.removeItem(PENDING_KEY);
      const parsed = JSON.parse(raw);
      if (parsed && typeof parsed.username === "string" && Date.now() - parsed.at <= PENDING_TTL_MS) {
        return parsed.username;
      }
    } catch {}
    return "";
  };

  const place = () => {
    state.frame = 0;
    if (!state.field) return;
    const role = form.role(state.field);
    if (!role) {
      leave();
      return;
    }
    const { x, y, width, height } = state.field.getBoundingClientRect();
    send({ kind: "login_field", role, x, y, width, height });
  };
  const follow = () => {
    if (state.field && !state.frame) state.frame = requestAnimationFrame(place);
  };
  const leave = () => {
    if (!state.field) return;
    state.field = null;
    send({ kind: "login_field_left" });
  };
  const submitted = (root) => {
    const directUser = form.username(root)?.value?.trim() ?? "";
    const filled = form.passwords(root).filter((input) => input.value);
    if (filled.length === 0) {
      if (directUser) savePendingUsername(directUser);
      return;
    }
    const username = directUser || takePendingUsername();
    send({ kind: "login_submitted", username, password: filled.at(-1).value });
  };

  addEventListener(
    "focusin",
    (event) => {
      const target = form.targetOf(event);
      if (!form.role(target)) {
        leave();
        return;
      }
      state.field = target;
      place();
    },
    true,
  );
  addEventListener(
    "focusout",
    (event) => {
      const target = form.targetOf(event);
      if (form.role(target) === "username" && target.value) savePendingUsername(target.value);
      if (target !== state.field || !document.hasFocus() || form.role(event.relatedTarget)) return;
      leave();
    },
    true,
  );
  addEventListener(
    "keydown",
    (event) => {
      const target = form.targetOf(event);
      if (event.key === "Escape") leave();
      if (event.key === "Enter" && form.role(target)) submitted(form.scope(target));
    },
    true,
  );
  addEventListener("submit", (event) => submitted(form.targetOf(event)), true);
  addEventListener(
    "click",
    (event) => {
      const control = form.submitter(form.targetOf(event));
      if (control) submitted(form.scope(control));
    },
    true,
  );
  addEventListener("scroll", follow, { capture: true, passive: true });
  addEventListener("resize", follow, { passive: true });
}
