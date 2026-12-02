function editNodeText(nodeName, edit, extra) {
  const name = nodeName.toUpperCase();
  const { condition, excludes } = scriptletOptions(extra);
  const included = matcher(condition);
  const excluded = excludes ? matcher(excludes) : () => false;
  const targeted = (node) => node.nodeName.toUpperCase() === name && included(node.textContent) && !excluded(node.textContent);
  const assignable = (node, text) => (node.nodeName === "SCRIPT" && window.trustedTypes ? trustedScript(text) : text);
  const apply = (node) => {
    if (!targeted(node)) return;
    const text = node.textContent;
    const next = edit(text);
    if (next !== text) node.textContent = assignable(node, next);
  };
  const visit = (root) => {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
    for (let node = root; node; node = walker.nextNode()) apply(node);
  };
  visit(document);
  new MutationObserver((records) => {
    records.forEach((record) => record.addedNodes.forEach(visit));
  }).observe(document, { childList: true, subtree: true });
}
