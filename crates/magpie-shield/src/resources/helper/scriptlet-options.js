function scriptletOptions(extra) {
  const pairs = [];
  for (let index = 0; index + 1 < extra.length; index += 2) pairs.push([extra[index], extra[index + 1]]);
  return Object.fromEntries(pairs);
}
