const fs = require("node:fs");
const vm = require("node:vm");

const { setup, script, probe } = JSON.parse(fs.readFileSync(0, "utf8"));
const cookies = new Map();
const storage = () => {
  const items = new Map();
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => items.set(key, String(value)),
    removeItem: (key) => items.delete(key),
  };
};

Object.assign(globalThis, {
  window: globalThis,
  addEventListener() {},
  location: { href: "https://site.example/page", hostname: "site.example", pathname: "/page", search: "" },
  localStorage: storage(),
  sessionStorage: storage(),
  document: {
    readyState: "complete",
    addEventListener() {},
    get cookie() {
      return [...cookies].map(([name, value]) => `${name}=${value}`).join("; ");
    },
    set cookie(text) {
      const [name, value] = text.split(";")[0].split("=");
      cookies.set(name, value);
    },
  },
});

const run = async () => {
  vm.runInThisContext(setup);
  vm.runInThisContext(script);
  const seen = await vm.runInThisContext(`(async () => (${probe}))()`);
  process.stdout.write(JSON.stringify(seen ?? null));
};

run();
