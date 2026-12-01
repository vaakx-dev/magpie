function xmlPruner(selector, check = "") {
  const XPATH = /^xpath\((.+)\)$/s;
  const select = (document, query) => {
    const xpath = XPATH.exec(query);
    if (!xpath) return [...document.querySelectorAll(query)];
    const result = document.evaluate(xpath[1], document, null, XPathResult.UNORDERED_NODE_SNAPSHOT_TYPE, null);
    return Array.from({ length: result.snapshotLength }, (_, index) => result.snapshotItem(index));
  };
  const remove = (node) => (node instanceof Attr ? node.ownerElement?.removeAttributeNode(node) : node.remove());
  return (text) => {
    const document = new DOMParser().parseFromString(text, "text/xml");
    if (document.querySelector("parsererror")) return text;
    if (check !== "" && select(document, check).length === 0) return text;
    const nodes = select(document, selector);
    if (nodes.length === 0) return text;
    nodes.forEach(remove);
    return new XMLSerializer().serializeToString(document);
  };
}
