((token) => {
  const bridge = window.chrome && window.chrome.webview;
  if (window !== window.top || !bridge) return null;
  const post = bridge.postMessage.bind(bridge);
  const stringify = JSON.stringify;
  const assign = Object.assign;
  const create = Object.create;

  return (message) => {
    const envelope = create(null);
    envelope.token = token;
    envelope.message = stringify(assign(create(null), message));
    post(stringify(envelope));
  };
})
