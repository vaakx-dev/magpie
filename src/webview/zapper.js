(send) => {
  if (!send || !['https:', 'http:'].includes(location.protocol)) return;
  const origin = location.origin;
  const sensitive = 'input,textarea,select,iframe,form,[contenteditable],script,style';
  const sheet = new CSSStyleSheet();
  let picker;
  for (const name of ['pointerdown','mousedown','pointerup','mouseup','click','auxclick']) {
    window.addEventListener(name, e => picker?.intercept(e), true);
  }
  window.addEventListener('keydown', e => {
    if (!picker || !e.isTrusted || e.key !== 'Escape') return;
    e.preventDefault();
    e.stopImmediatePropagation();
    picker.close();
  }, true);
  const unique = (path, target) => {
    const matches = document.querySelectorAll(path);
    return matches.length === 1 && matches[0] === target;
  };
  function selector(target) {
    let path = '';
    let node = target;
    for (let depth = 0; depth < 12 && node && node !== document.body; depth++) {
      const tail = path ? '>' + path : '';
      if (/^[a-zA-Z_][\w-]*$/.test(node.id)) {
        const byId = '#' + node.id + tail;
        if (byId.length <= 512 && unique(byId, target)) return byId;
      }
      if (!/^[a-z][a-z0-9-]*$/.test(node.localName)) return;
      let n = 1;
      for (let prev = node.previousElementSibling; prev; prev = prev.previousElementSibling) {
        if (prev.localName === node.localName) n++;
      }
      path = `${node.localName}:nth-of-type(${n})${tail}`;
      if (path.length > 512) return;
      if (unique(path, target)) return path;
      node = node.parentElement;
    }
  }
  function begin(session) {
    if (!document.body) return;
    picker?.close();
    const host = document.createElement('div');
    host.style.cssText = 'all:initial!important;position:fixed!important;inset:0!important;pointer-events:none!important;z-index:2147483647!important';
    const shadow = host.attachShadow({mode:'closed'});
    const box = document.createElement('div');
    const bar = document.createElement('div');
    bar.style.cssText = 'pointer-events:auto;position:absolute;bottom:20px;left:50%;transform:translateX(-50%);background:#202124;color:white;border-radius:12px;padding:12px;font:14px system-ui;white-space:nowrap;box-shadow:0 4px 24px #0004';
    const label = document.createElement('span');
    const undo = document.createElement('button');
    const done = document.createElement('button');
    undo.textContent = 'Undo';
    done.textContent = 'Done';
    for (const button of [undo, done]) button.style.cssText = 'margin-left:12px;border:0;border-radius:6px;padding:6px 10px;cursor:pointer';
    bar.append(label, undo, done);
    shadow.append(box, bar);
    document.documentElement.append(host);
    const controller = new AbortController();
    const options = {capture:true, signal:controller.signal};
    const close = () => {controller.abort();host.remove();picker = null;send({kind:'done',session});};
    undo.onclick = e => { if (e.isTrusted) send({kind:'undo',session}); };
    done.onclick = e => { if (e.isTrusted) close(); };
    const candidate = e => {
      const node = e.target;
      return node instanceof HTMLElement && document.body.contains(node) && node !== document.body && !node.closest(sensitive) && !node.querySelector(sensitive) ? node : null;
    };
    window.addEventListener('pointermove', e => {
      const rect = candidate(e)?.getBoundingClientRect();
      box.style.cssText = rect ? `position:absolute;outline:2px solid #568cff;background:#568cff30;left:${rect.left}px;top:${rect.top}px;width:${rect.width}px;height:${rect.height}px` : 'display:none';
    }, options);
    const intercept = e => {
      if (!e.isTrusted || e.target === host) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      if (e.type !== 'click' || e.button !== 0) return;
      const node = candidate(e);
      const path = node && selector(node);
      if (path) send({kind:'hide',session,selector:path});
      else label.textContent = 'Select a smaller element';
      box.style.display = 'none';
    };
    picker = {label, undo, close, intercept};
  }
  window.chrome.webview.addEventListener('message', e => {
    const data = e.data;
    if (data?.kind !== 'magpie-zapper' || data.origin !== origin) return;
    if (data.session) begin(data.session);
    if (picker) {
      picker.label.textContent = data.rules.length ? `${data.rules.length} hidden` : 'Select an element to hide';
      picker.undo.disabled = !data.rules.length;
    }
    sheet.replaceSync(data.rules.map(path => `${path}{display:none!important}`).join('\n'));
    if (!document.adoptedStyleSheets.includes(sheet) && data.rules.length) document.adoptedStyleSheets.push(sheet);
  });
}
