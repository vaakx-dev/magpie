function editInboundObject(chain, position, edit) {
  const index = Number(position);
  proxyApply(chain, ({ args, call }) => {
    if (!reachable(args[index])) return call();
    const edited = [...args];
    edited[index] = edit(JSON.parse(JSON.stringify(args[index])));
    return call(edited);
  });
}
