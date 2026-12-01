function trustedEditInboundObject(chain, position, query) {
  editInboundObject(chain, position, trustedJsonEditor(query));
}
