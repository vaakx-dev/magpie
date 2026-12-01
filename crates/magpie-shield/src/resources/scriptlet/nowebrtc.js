function nowebrtc() {
  const noop = () => {};
  class StubPeerConnection {
    close() {}
    createDataChannel() {
      return { close: noop, send: noop };
    }
    createOffer() {
      return Promise.resolve({});
    }
    setLocalDescription() {
      return Promise.resolve();
    }
    addEventListener() {}
    removeEventListener() {}
  }
  window.RTCPeerConnection = StubPeerConnection;
  window.webkitRTCPeerConnection = StubPeerConnection;
}
