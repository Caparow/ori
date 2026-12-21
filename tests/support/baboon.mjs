import * as api from "../../api/browser.mjs";

export function binding(method) {
  const key = method.toLowerCase();
  const [service, namespace] = Object.entries(api).find(([, ns]) => ns.methods?.[key]);
  const { In, Out } = namespace.methods[key];
  return { service, In, Out, Client: namespace[service + "Client"] };
}
