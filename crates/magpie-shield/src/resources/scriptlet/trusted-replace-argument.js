function trustedReplaceArgument(chain, position, raw, ...extra) {
  const { condition } = scriptletOptions(extra);
  const matchesCondition = matcher(condition);
  const index = Number(position);
  const replacement = trustedConstant(raw);
  proxyApply(chain, ({ args, call }) => {
    const at = index < 0 ? args.length + index : index;
    if (!matchesCondition(String(args[at]))) return call();
    const replaced = [...args];
    replaced[at] = replacement;
    return call(replaced);
  });
}
