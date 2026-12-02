function trustedScript(text) {
  trustedScript.policy ??= trustedTypes.createPolicy("magpie-script", { createScript: (source) => source });
  return trustedScript.policy.createScript(text);
}
