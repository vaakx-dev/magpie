function editInboundObject(chain, position, path) {
  const index = Number(position);
  const { parse, stringify } = nativeJson();
  proxyApply(chain, ({ args, call }) => {
    const inbound = args[index];
    if (!reachable(inbound) || !path.matches(inbound)) return call();
    const edited = [...args];
    edited[index] = path.edit(parse(stringify(inbound)));
    return call(edited);
  });
}
