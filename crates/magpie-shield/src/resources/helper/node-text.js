function editNodeText(nodeName, edit) {
  const name = nodeName.toUpperCase();
  const apply = (node) => {
    if (node.nodeName.toUpperCase() !== name) return;
    const text = node.textContent;
    const next = edit(text);
    if (next !== text) node.textContent = next;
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
